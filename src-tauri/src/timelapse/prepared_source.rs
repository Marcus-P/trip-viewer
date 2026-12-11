//! One seekable, stream-copied source per input set for the active trip.
//! All tiers share it. No footage is retained in an application RAM buffer;
//! the operating system can reclaim its normal file cache under memory pressure.
use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use super::CancelFlag;
use crate::error::AppError;

#[derive(Clone, Hash, PartialEq, Eq)]
struct Stamp {
    path: String,
    size: u64,
    modified: SystemTime,
}

fn stamps(paths: &[String]) -> Result<Vec<Stamp>, AppError> {
    paths
        .iter()
        .map(|path| {
            let metadata = fs::metadata(path)?;
            Ok(Stamp {
                path: path.clone(),
                size: metadata.len(),
                modified: metadata.modified()?,
            })
        })
        .collect()
}

type Slot = Arc<Mutex<Option<PathBuf>>>;

pub struct PreparedSources {
    root: PathBuf,
    slots: Mutex<HashMap<Vec<Stamp>, Slot>>,
    /// Serialize large writes, including different channels. Concurrent encoders
    /// can still read completed sources; no second preparation races the disk.
    preparing: Mutex<()>,
    lease: Mutex<Option<fs::File>>,
    owned: AtomicBool,
}

impl PreparedSources {
    pub fn new(parent: &Path) -> Self {
        Self {
            root: parent.join(format!("tripviewer-source-{}", uuid::Uuid::new_v4())),
            slots: Mutex::new(HashMap::new()),
            preparing: Mutex::new(()),
            lease: Mutex::new(None),
            owned: AtomicBool::new(false),
        }
    }

    fn ensure_root(&self) -> Result<(), AppError> {
        let mut lease = self
            .lease
            .lock()
            .map_err(|_| AppError::Internal("cache lease mutex poisoned".into()))?;
        if lease.is_some() {
            return Ok(());
        }
        let parent = self
            .root
            .parent()
            .ok_or_else(|| AppError::Internal("source cache has no parent".into()))?;
        fs::create_dir_all(parent)?;
        cleanup_abandoned(parent);
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        builder.create(&self.root)?;
        self.owned.store(true, Ordering::Relaxed);
        let mut file = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(self.root.join(".lease"))?;
        file.try_lock()
            .map_err(|error| AppError::Internal(format!("cache lease failed: {error}")))?;
        file.write_all(CACHE_MARKER)?;
        file.sync_all()?;
        *lease = Some(file);
        Ok(())
    }

    pub fn acquire(
        &self,
        sources: &[String],
        cancel: &CancelFlag,
        prepare: impl FnOnce(&Path) -> Result<(), AppError>,
    ) -> Result<PathBuf, AppError> {
        let key = stamps(sources)?;
        let slot = self
            .slots
            .lock()
            .map_err(|_| AppError::Internal("source cache mutex poisoned".into()))?
            .entry(key.clone())
            .or_insert_with(|| Arc::new(Mutex::new(None)))
            .clone();
        // Completion of the producer releases this lock; waiters do not poll a
        // timer or treat an incompletely written file as ready.
        let mut ready = slot
            .lock()
            .map_err(|_| AppError::Internal("source preparation mutex poisoned".into()))?;
        if cancel.load(Ordering::Relaxed) {
            return Err(AppError::Internal("cancelled".into()));
        }
        if let Some(path) = ready
            .as_ref()
            .filter(|path| fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() > 0))
        {
            return Ok(path.clone());
        }
        let _writer = self
            .preparing
            .lock()
            .map_err(|_| AppError::Internal("source writer mutex poisoned".into()))?;
        if cancel.load(Ordering::Relaxed) {
            return Err(AppError::Internal("cancelled".into()));
        }
        self.ensure_root()?;
        let estimate = key
            .iter()
            .try_fold(0u64, |sum, stamp| sum.checked_add(stamp.size))
            .ok_or_else(|| AppError::Internal("source sizes overflow".into()))?;
        let required = estimate
            .saturating_add(estimate / 10)
            .saturating_add(super::storage::RESERVE);
        if crate::import::diskspace::free_disk_space(&self.root)? < required {
            return Err(AppError::StorageFull("Not enough space in the local timelapse cache. Choose a cache folder on a larger drive.".into()));
        }
        let partial = PrivateSource {
            path: self.root.join(format!("{}.mp4", uuid::Uuid::new_v4())),
            remove: true,
        };
        prepare(&partial.path)?;
        if fs::metadata(&partial.path)?.len() == 0 || stamps(sources)? != key {
            return Err(AppError::Internal(
                "Source changed during preparation, or prepared source is empty".into(),
            ));
        }
        *ready = Some(partial.path.clone());
        let mut committed = partial;
        committed.remove = false;
        Ok(committed.path.clone())
    }
}

impl Drop for PreparedSources {
    fn drop(&mut self) {
        // Release only after every worker has joined. Stale cleanup uses the
        // same OS lock, not elapsed time or a guessed process lifetime.
        if let Ok(lease) = self.lease.get_mut() {
            lease.take();
        }
        // A unique private directory only; never sweep a user-selected parent.
        if self.owned.load(Ordering::Relaxed) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }
}

const CACHE_MARKER: &[u8] = b"TripViewer prepared-source cache v1\n";

fn cleanup_abandoned(parent: &Path) {
    let Ok(entries) = fs::read_dir(parent) else {
        return;
    };
    for entry in entries.flatten() {
        if !entry
            .file_name()
            .to_string_lossy()
            .starts_with("tripviewer-source-")
            || !entry.file_type().is_ok_and(|kind| kind.is_dir())
        {
            continue;
        }
        let marker = entry.path().join(".lease");
        if !fs::symlink_metadata(&marker).is_ok_and(|meta| meta.is_file()) {
            continue;
        }
        let Ok(mut file) = fs::OpenOptions::new().read(true).write(true).open(marker) else {
            continue;
        };
        if file.try_lock().is_err() {
            continue;
        }
        let mut contents = Vec::new();
        if Read::by_ref(&mut file)
            .take(128)
            .read_to_end(&mut contents)
            .is_err()
            || contents != CACHE_MARKER
        {
            continue;
        }
        drop(file);
        let _ = fs::remove_dir_all(entry.path());
    }
}

pub(super) struct PrivateSource {
    pub path: PathBuf,
    pub remove: bool,
}
impl Drop for PrivateSource {
    fn drop(&mut self) {
        if self.remove {
            let _ = fs::remove_file(&self.path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    #[test]
    fn concurrent_tiers_prepare_once_and_keep_the_source_until_consumers_finish() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("input.mp4");
        fs::write(&input, b"synthetic compressed input").unwrap();
        let sources = vec![input.to_string_lossy().into_owned()];
        let count = AtomicUsize::new(0);
        let cache = PreparedSources::new(dir.path());
        let cancel = super::super::worker::new_cancel_flag();
        let barrier = std::sync::Barrier::new(3);
        let paths = std::thread::scope(|scope| {
            let handles: Vec<_> = (0..3)
                .map(|_| {
                    scope.spawn(|| {
                        barrier.wait();
                        cache
                            .acquire(&sources, &cancel, |path| {
                                count.fetch_add(1, Ordering::Relaxed);
                                fs::write(path, b"prepared input")?;
                                Ok(())
                            })
                            .unwrap()
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|handle| handle.join().unwrap())
                .collect::<Vec<_>>()
        });
        assert_eq!(count.load(Ordering::Relaxed), 1);
        assert!(paths.iter().all(|path| path == &paths[0]));
        assert!(paths[0].is_file());
        drop(cache);
        assert!(!paths[0].exists());
        assert!(input.is_file());
    }

    #[test]
    fn changed_input_and_input_order_do_not_reuse_an_old_preparation() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.mp4");
        let b = dir.path().join("b.mp4");
        fs::write(&a, b"a").unwrap();
        fs::write(&b, b"b").unwrap();
        let inputs = vec![
            a.to_string_lossy().into_owned(),
            b.to_string_lossy().into_owned(),
        ];
        let cache = PreparedSources::new(dir.path());
        let cancel = super::super::worker::new_cancel_flag();
        let prepare = |path: &Path| {
            fs::write(path, b"prepared")?;
            Ok(())
        };
        let first = cache.acquire(&inputs, &cancel, prepare).unwrap();
        let reversed = cache
            .acquire(
                &inputs.iter().rev().cloned().collect::<Vec<_>>(),
                &cancel,
                prepare,
            )
            .unwrap();
        assert_ne!(first, reversed);
        fs::write(&a, b"changed input length").unwrap();
        assert_ne!(first, cache.acquire(&inputs, &cancel, prepare).unwrap());
    }

    #[test]
    fn failed_and_cancelled_preparations_are_not_published_or_reused() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("input.mp4");
        fs::write(&input, b"input").unwrap();
        let sources = vec![input.to_string_lossy().into_owned()];
        let cache = PreparedSources::new(dir.path());
        let cancel = super::super::worker::new_cancel_flag();
        let mut partial = PathBuf::new();
        assert!(cache
            .acquire(&sources, &cancel, |path| {
                partial = path.to_path_buf();
                fs::write(path, b"incomplete")?;
                Err(AppError::Internal("synthetic failure".into()))
            })
            .is_err());
        assert!(!partial.exists());
        let path = cache
            .acquire(&sources, &cancel, |path| {
                fs::write(path, b"complete")?;
                Ok(())
            })
            .unwrap();
        assert_eq!(fs::read(path).unwrap(), b"complete");
        cancel.store(true, Ordering::Relaxed);
        assert!(cache
            .acquire(&sources, &cancel, |_| panic!(
                "cancelled work must not start"
            ))
            .is_err());
    }
}

#[cfg(test)]
mod cleanup_tests {
    use super::*;

    #[test]
    fn cleanup_preserves_active_cache_and_unrelated_user_files() {
        let parent = tempfile::tempdir().unwrap();
        let input = parent.path().join("recording.mp4");
        fs::write(&input, b"input").unwrap();
        let inputs = vec![input.to_string_lossy().into_owned()];
        let cache = PreparedSources::new(parent.path());
        let prepared = cache
            .acquire(&inputs, &super::super::worker::new_cancel_flag(), |path| {
                fs::write(path, b"prepared")?;
                Ok(())
            })
            .unwrap();
        cleanup_abandoned(cache.root.parent().unwrap());
        assert!(prepared.is_file());
        assert!(input.is_file());
        drop(cache);
        assert!(!prepared.exists());
        assert!(input.is_file());
    }

    #[test]
    fn terminated_cache_is_reclaimed_by_its_marker_and_released_lock() {
        let parent = tempfile::tempdir().unwrap();
        let stale = parent.path().join("tripviewer-source-stale");
        let unrelated = parent.path().join("tripviewer-source-user-folder");
        fs::create_dir(&stale).unwrap();
        fs::create_dir(&unrelated).unwrap();
        fs::write(stale.join(".lease"), CACHE_MARKER).unwrap();
        fs::write(stale.join("source.mp4"), b"orphaned temporary source").unwrap();
        fs::write(unrelated.join("notes.txt"), b"keep user content").unwrap();
        cleanup_abandoned(parent.path());
        assert!(!stale.exists());
        assert!(unrelated.join("notes.txt").is_file());
    }
}

#[cfg(test)]
mod invalidation_tests {
    use super::*;

    #[test]
    fn changes_during_preparation_are_rejected_before_publication() {
        let parent = tempfile::tempdir().unwrap();
        let input = parent.path().join("recording.mp4");
        fs::write(&input, b"input").unwrap();
        let sources = vec![input.to_string_lossy().into_owned()];
        let cache = PreparedSources::new(parent.path());
        let mut output = PathBuf::new();
        let result = cache.acquire(&sources, &super::super::worker::new_cancel_flag(), |path| {
            output = path.to_path_buf();
            fs::write(path, b"prepared")?;
            fs::write(&input, b"changed during preparation")?;
            Ok(())
        });
        assert!(result.is_err());
        assert!(!output.exists());
        assert_eq!(fs::read(input).unwrap(), b"changed during preparation");
    }
}

#[cfg(test)]
mod ownership_tests {
    use super::*;

    #[test]
    fn failed_directory_creation_does_not_claim_or_remove_existing_content() {
        let parent = tempfile::tempdir().unwrap();
        let input = parent.path().join("input.mp4");
        fs::write(&input, b"input").unwrap();
        let cache = PreparedSources::new(parent.path());
        fs::create_dir(&cache.root).unwrap();
        let existing = cache.root.join("existing.txt");
        fs::write(&existing, b"keep").unwrap();
        assert!(cache
            .acquire(
                &[input.to_string_lossy().into_owned()],
                &super::super::worker::new_cancel_flag(),
                |_| unreachable!()
            )
            .is_err());
        drop(cache);
        assert_eq!(fs::read(existing).unwrap(), b"keep");
    }
}
