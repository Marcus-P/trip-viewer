//! One seekable, stream-copied source per input set for its selected channel jobs.
//! All tiers share it. No footage is retained in an application RAM buffer;
//! the operating system can reclaim its normal file cache under memory pressure.
use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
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

#[derive(Default)]
struct SourceFile {
    ready: Option<(Vec<Stamp>, PathBuf)>,
    obsolete: Vec<PathBuf>,
}

#[derive(Default)]
struct SourceSlot {
    file: Mutex<SourceFile>,
    active: AtomicBool,
    retired: AtomicBool,
}

type Slot = Arc<SourceSlot>;
type Capacity = Arc<dyn Fn(&Path) -> Result<u64, AppError> + Send + Sync>;

struct Waiting<'a>(&'a AtomicUsize);
impl Drop for Waiting<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

pub struct PreparedSources {
    root: PathBuf,
    slots: Mutex<HashMap<Vec<String>, Slot>>,
    waiting: AtomicUsize,
    prefetch: Arc<super::prefetch::Control>,
    capacity: Capacity,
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
            waiting: AtomicUsize::new(0),
            prefetch: Arc::new(super::prefetch::Control::default()),
            capacity: Arc::new(crate::import::diskspace::free_disk_space),
            preparing: Mutex::new(()),
            lease: Mutex::new(None),
            owned: AtomicBool::new(false),
        }
    }

    #[cfg(test)]
    pub(super) fn with_test_budget(mut self, budget: u64) -> Self {
        self.capacity = Arc::new(move |root| {
            let used: u64 = fs::read_dir(root)?
                .flatten()
                .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "mp4"))
                .filter_map(|entry| entry.metadata().ok())
                .map(|meta| meta.len())
                .sum();
            Ok(budget.saturating_sub(used))
        });
        self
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

    fn slot(&self, sources: &[String]) -> Result<Slot, AppError> {
        Ok(self
            .slots
            .lock()
            .map_err(|_| AppError::Internal("source cache mutex poisoned".into()))?
            .entry(sources.to_vec())
            .or_default()
            .clone())
    }

    pub fn acquire(
        &self,
        sources: &[String],
        cancel: &CancelFlag,
        prepare: impl FnOnce(&Path) -> Result<(), AppError>,
    ) -> Result<PathBuf, AppError> {
        self.acquire_inner(sources, cancel, None, |path, _| prepare(path))?
            .ok_or_else(|| AppError::Internal("camera source already completed".into()))
    }

    pub fn try_prefetch(
        &self,
        sources: &[String],
        cancel: &CancelFlag,
        prepare: impl FnOnce(&Path, &CancelFlag) -> Result<(), AppError>,
    ) -> Result<Option<PathBuf>, AppError> {
        let local = super::worker::new_cancel_flag();
        let result = self.acquire_inner(sources, cancel, Some(&local), |path, flag| {
            prepare(path, flag.expect("prefetch has a local cancellation flag"))
        });
        match result {
            Err(error)
                if super::storage::is_space_error(&error)
                    || (local.load(Ordering::Relaxed) && !cancel.load(Ordering::Relaxed)) =>
            {
                Ok(None)
            }
            result => result,
        }
    }

    fn acquire_inner(
        &self,
        sources: &[String],
        cancel: &CancelFlag,
        local: Option<&CancelFlag>,
        prepare: impl FnOnce(&Path, Option<&CancelFlag>) -> Result<(), AppError>,
    ) -> Result<Option<PathBuf>, AppError> {
        let key = stamps(sources)?;
        let slot = self.slot(sources)?;
        let speculative = local.is_some();
        {
            let file = slot
                .file
                .lock()
                .map_err(|_| AppError::Internal("source preparation mutex poisoned".into()))?;
            if cancel.load(Ordering::Relaxed) {
                return Err(AppError::Internal("cancelled".into()));
            }
            if slot.retired.load(Ordering::Relaxed)
                || (speculative && slot.active.load(Ordering::Relaxed))
            {
                return Ok(None);
            }
            if !speculative {
                slot.active.store(true, Ordering::Relaxed);
            }
            if let Some((signature, path)) = &file.ready {
                if *signature == key && fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() > 0)
                {
                    if !speculative {
                        self.prefetch.resume();
                    }
                    return Ok(Some(path.clone()));
                }
            }
        }
        // Never hold a slot while waiting for the writer: recovery can reclaim
        // unused completed sources without a writer/slot lock inversion.
        let _waiting = if speculative {
            None
        } else {
            self.waiting.fetch_add(1, Ordering::Relaxed);
            self.prefetch.cancel_and_wait();
            Some(Waiting(&self.waiting))
        };
        let mut writer = self
            .preparing
            .lock()
            .map_err(|_| AppError::Internal("source writer mutex poisoned".into()))?;
        if speculative && self.waiting.load(Ordering::Relaxed) > 0 {
            return Ok(None);
        }
        let mut file = slot
            .file
            .lock()
            .map_err(|_| AppError::Internal("source preparation mutex poisoned".into()))?;
        if cancel.load(Ordering::Relaxed) {
            return Err(AppError::Internal("cancelled".into()));
        }
        if slot.retired.load(Ordering::Relaxed)
            || (speculative && slot.active.load(Ordering::Relaxed))
        {
            return Ok(None);
        }
        if let Some((signature, path)) = &file.ready {
            if *signature == key && fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() > 0) {
                return Ok(Some(path.clone()));
            }
        }
        self.ensure_root()?;
        let estimate = key
            .iter()
            .try_fold(0u64, |sum, stamp| sum.checked_add(stamp.size))
            .ok_or_else(|| AppError::Internal("source sizes overflow".into()))?;
        let required = estimate
            .saturating_add(estimate / 10)
            .saturating_add(super::storage::RESERVE);
        if (self.capacity)(&self.root)? < required {
            if speculative {
                return Ok(None);
            }
            drop(file);
            drop(writer);
            self.discard_unused();
            writer = self
                .preparing
                .lock()
                .map_err(|_| AppError::Internal("source writer mutex poisoned".into()))?;
            file = slot
                .file
                .lock()
                .map_err(|_| AppError::Internal("source preparation mutex poisoned".into()))?;
            let available = (self.capacity)(&self.root)?;
            if available < required {
                return Err(AppError::StorageFull(format!(
                    "Not enough space for one camera source in the local working cache: {} required (including the 4-GiB safety reserve), {} available. Choose a larger cache drive.",
                    crate::import::diskspace::format_bytes(required),
                    crate::import::diskspace::format_bytes(available),
                )));
            }
        }
        // Created before `partial`, so error unwinding removes the partial file
        // before waking a foreground recovery waiting on this permit.
        let _permit = if let Some(local) = local {
            match self.prefetch.begin(local.clone()) {
                Some(permit) => Some(permit),
                None => return Ok(None),
            }
        } else {
            None
        };
        let partial = PrivateSource {
            path: self.root.join(format!("{}.mp4", uuid::Uuid::new_v4())),
            remove: true,
        };
        prepare(&partial.path, local)?;
        if cancel.load(Ordering::Relaxed) || local.is_some_and(|flag| flag.load(Ordering::Relaxed))
        {
            return Err(AppError::Internal("cancelled".into()));
        }
        if fs::metadata(&partial.path)?.len() == 0 || stamps(sources)? != key {
            return Err(AppError::Internal(
                "Source changed during preparation, or prepared source is empty".into(),
            ));
        }
        if let Some((_, old)) = file.ready.take() {
            file.obsolete.push(old);
        }
        file.ready = Some((key, partial.path.clone()));
        let mut committed = partial;
        committed.remove = false;
        drop(file);
        drop(writer);
        if !speculative {
            self.prefetch.resume();
        }
        Ok(Some(committed.path.clone()))
    }

    /// Stop only speculation and wait for its real completion/partial cleanup.
    pub fn reclaim_prefetch(&self) {
        self.prefetch.cancel_and_wait();
        self.discard_unused();
    }

    fn discard_unused(&self) {
        let slots: Vec<_> = match self.slots.lock() {
            Ok(slots) => slots.values().cloned().collect(),
            Err(_) => return,
        };
        for slot in slots {
            if slot.active.load(Ordering::Relaxed) {
                continue;
            }
            if let Ok(mut file) = slot.file.lock() {
                if !slot.active.load(Ordering::Relaxed) {
                    remove_sources(&mut file);
                }
            }
        }
    }

    /// The scheduler calls this only after every selected tier for this input
    /// set has joined. No encoder can still be reading a deleted source.
    pub fn finish_channel(&self, sources: &[String]) {
        if let Ok(slot) = self.slot(sources) {
            if let Ok(mut file) = slot.file.lock() {
                slot.retired.store(true, Ordering::Relaxed);
                slot.active.store(false, Ordering::Relaxed);
                remove_sources(&mut file);
            }
        }
        self.prefetch.resume();
    }

    pub fn prefetch_progress(
        self: &Arc<Self>,
        local: CancelFlag,
    ) -> super::progress::ProgressCallback {
        let cache = self.clone();
        Arc::new(move |_| {
            if !(cache.capacity)(&cache.root)
                .is_ok_and(|available| available >= super::storage::RESERVE)
            {
                local.store(true, Ordering::Relaxed);
            }
        })
    }
}

fn remove_sources(file: &mut SourceFile) {
    if let Some((_, path)) = file.ready.take() {
        let _ = fs::remove_file(path);
    }
    for path in file.obsolete.drain(..) {
        let _ = fs::remove_file(path);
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

#[cfg(test)]
mod pressure_tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    fn bounded_cache(parent: &Path, budget: u64) -> PreparedSources {
        PreparedSources::new(parent).with_test_budget(budget)
    }

    #[test]
    fn single_source_budget_finishes_all_tiers_then_frees_space_for_each_channel() {
        let dir = tempfile::tempdir().unwrap();
        let cache = bounded_cache(dir.path(), super::super::storage::RESERVE + 150);
        let cancel = super::super::worker::new_cancel_flag();
        let count = AtomicUsize::new(0);
        let inputs: Vec<_> = (0..3)
            .map(|i| {
                let path = dir.path().join(format!("input-{i}.mp4"));
                fs::write(&path, [0; 100]).unwrap();
                vec![path.to_string_lossy().into_owned()]
            })
            .collect();
        for (index, sources) in inputs.iter().enumerate() {
            let prepared = cache
                .acquire(sources, &cancel, |path| {
                    count.fetch_add(1, Ordering::Relaxed);
                    fs::write(path, [1; 100])?;
                    Ok(())
                })
                .unwrap();
            if let Some(next) = inputs.get(index + 1) {
                assert!(cache
                    .try_prefetch(next, &cancel, |_, _| {
                        panic!("a source that cannot fit must not start writing")
                    })
                    .unwrap()
                    .is_none());
            }
            for _tier in [8, 16, 60] {
                assert_eq!(
                    cache
                        .acquire(sources, &cancel, |_| {
                            panic!("selected tiers must reuse the completed source")
                        })
                        .unwrap(),
                    prepared
                );
            }
            cache.finish_channel(sources);
            assert!(!prepared.exists());
            assert!(Path::new(&sources[0]).exists());
            assert!(!cancel.load(Ordering::Relaxed));
        }
        assert_eq!(count.load(Ordering::Relaxed), 3);
    }

    #[test]
    fn partial_prefetch_is_removed_without_cancelling_or_removing_the_active_source() {
        let dir = tempfile::tempdir().unwrap();
        let cache = PreparedSources::new(dir.path());
        let cancel = super::super::worker::new_cancel_flag();
        let a = dir.path().join("a.mp4");
        let b = dir.path().join("b.mp4");
        fs::write(&a, b"input").unwrap();
        fs::write(&b, b"input").unwrap();
        let active = cache
            .acquire(&[a.to_string_lossy().into_owned()], &cancel, |path| {
                fs::write(path, b"active")?;
                Ok(())
            })
            .unwrap();
        let mut partial = PathBuf::new();
        let result = cache
            .try_prefetch(
                &[b.to_string_lossy().into_owned()],
                &cancel,
                |path, local| {
                    partial = path.to_path_buf();
                    fs::write(path, b"partial")?;
                    local.store(true, Ordering::Relaxed);
                    Err(AppError::Internal("cancelled".into()))
                },
            )
            .unwrap();
        assert!(result.is_none());
        assert!(!partial.exists());
        assert!(active.is_file());
        assert!(!cancel.load(Ordering::Relaxed));
        assert!(a.is_file() && b.is_file());
    }

    #[test]
    fn foreground_can_reclaim_completed_unused_prefetch_before_reporting_capacity_failure() {
        let dir = tempfile::tempdir().unwrap();
        let cache = bounded_cache(dir.path(), super::super::storage::RESERVE + 250);
        let cancel = super::super::worker::new_cancel_flag();
        let future = dir.path().join("future.mp4");
        let current = dir.path().join("current.mp4");
        fs::write(&future, [0; 100]).unwrap();
        fs::write(&current, [0; 200]).unwrap();
        let old = cache
            .try_prefetch(
                &[future.to_string_lossy().into_owned()],
                &cancel,
                |path, _| {
                    fs::write(path, [1; 100])?;
                    Ok(())
                },
            )
            .unwrap()
            .unwrap();
        let ready = cache
            .acquire(&[current.to_string_lossy().into_owned()], &cancel, |path| {
                fs::write(path, [2; 200])?;
                Ok(())
            })
            .unwrap();
        assert!(!old.exists());
        assert!(ready.is_file());
        assert!(!cancel.load(Ordering::Relaxed));
    }

    #[test]
    fn recovery_waits_for_active_prefetch_cleanup_and_preserves_foreground_source() {
        let dir = tempfile::tempdir().unwrap();
        let cache = PreparedSources::new(dir.path());
        let cancel = super::super::worker::new_cancel_flag();
        let a = dir.path().join("a.mp4");
        let b = dir.path().join("b.mp4");
        fs::write(&a, b"input").unwrap();
        fs::write(&b, b"input").unwrap();
        let active = cache
            .acquire(&[a.to_string_lossy().into_owned()], &cancel, |path| {
                fs::write(path, b"active")?;
                Ok(())
            })
            .unwrap();
        let (started, ready) = std::sync::mpsc::channel();
        std::thread::scope(|scope| {
            let cache = &cache;
            let cancel = &cancel;
            let worker = scope.spawn(move || {
                cache.try_prefetch(
                    &[b.to_string_lossy().into_owned()],
                    cancel,
                    |path, local| {
                        fs::write(path, b"partial")?;
                        started.send(path.to_path_buf()).unwrap();
                        let deadline =
                            std::time::Instant::now() + std::time::Duration::from_secs(5);
                        while !local.load(Ordering::Relaxed) {
                            assert!(
                                std::time::Instant::now() < deadline,
                                "recovery did not cancel prefetch"
                            );
                            std::thread::yield_now();
                        }
                        Err(AppError::Internal("cancelled".into()))
                    },
                )
            });
            let partial = ready
                .recv_timeout(std::time::Duration::from_secs(5))
                .unwrap();
            cache.reclaim_prefetch();
            assert!(
                !partial.exists(),
                "recovery returned before partial cleanup"
            );
            assert!(worker.join().unwrap().unwrap().is_none());
        });
        assert!(active.is_file());
        assert!(!cancel.load(Ordering::Relaxed));
    }

    #[test]
    fn essential_source_capacity_failure_is_reported_before_writing() {
        let dir = tempfile::tempdir().unwrap();
        let cache = bounded_cache(dir.path(), super::super::storage::RESERVE + 100);
        let input = dir.path().join("input.mp4");
        fs::write(&input, [0; 200]).unwrap();
        let error = cache
            .acquire(
                &[input.to_string_lossy().into_owned()],
                &super::super::worker::new_cancel_flag(),
                |_| panic!("insufficient capacity must prevent preparation"),
            )
            .unwrap_err();
        assert!(matches!(error, AppError::StorageFull(_)));
        assert!(input.is_file());
    }

    #[test]
    fn retired_channels_cannot_be_recreated_by_delayed_prefetch() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("input.mp4");
        fs::write(&input, b"input").unwrap();
        let paths = vec![input.to_string_lossy().into_owned()];
        let cache = PreparedSources::new(dir.path());
        let cancel = super::super::worker::new_cancel_flag();
        let path = cache
            .acquire(&paths, &cancel, |path| {
                fs::write(path, b"ready")?;
                Ok(())
            })
            .unwrap();
        cache.finish_channel(&paths);
        assert!(!path.exists());
        assert!(cache
            .try_prefetch(&paths, &cancel, |_, _| panic!("retired"))
            .unwrap()
            .is_none());
        assert!(input.is_file());
    }
}
