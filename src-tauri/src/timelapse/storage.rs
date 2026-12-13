//! Run-wide storage safety, checked at actual FFmpeg progress events.
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use super::progress::ProgressCallback;
use super::CancelFlag;
use crate::error::AppError;

pub(super) const RESERVE: u64 = 4 * 1024 * 1024 * 1024;

pub(super) struct StorageGuard {
    cancel: CancelFlag,
    roots: Vec<(PathBuf, &'static str)>,
    error: Mutex<Option<String>>,
    recovery: Mutex<Option<Arc<dyn Fn() + Send + Sync>>>,
}

impl StorageGuard {
    pub fn new(cancel: CancelFlag, roots: Vec<(PathBuf, &'static str)>) -> Self {
        Self {
            cancel,
            roots,
            error: Mutex::new(None),
            recovery: Mutex::new(None),
        }
    }

    pub fn set_recovery(&self, recovery: Option<Arc<dyn Fn() + Send + Sync>>) {
        if let Ok(mut current) = self.recovery.lock() {
            *current = recovery;
        }
    }

    pub fn check(&self) {
        self.check_with(|path| {
            let existing = path
                .ancestors()
                .find(|parent| parent.is_dir())
                .ok_or_else(|| AppError::Internal("storage folder unavailable".into()))?;
            crate::import::diskspace::free_disk_space(existing)
        });
    }

    fn check_with(&self, free: impl Fn(&Path) -> Result<u64, AppError>) {
        if self.cancel.load(Ordering::Relaxed) {
            return;
        }
        for (path, label) in &self.roots {
            let mut available = free(path);
            if available.as_ref().is_ok_and(|bytes| *bytes < RESERVE) {
                let recovery = self
                    .recovery
                    .lock()
                    .ok()
                    .and_then(|current| current.clone());
                if let Some(recovery) = recovery {
                    // Wait for speculative-file cleanup, then inspect actual
                    // free space again before deciding to stop the whole run.
                    recovery();
                    available = free(path);
                }
            }
            match available {
                Ok(available) if available < RESERVE => {
                    self.stop(format!(
                        "Encoding stopped: {label} has only {} free; the safety reserve is 4 GiB. Free space or change the local cache folder, then restart unfinished work. Completed videos are retained.",
                        crate::import::diskspace::format_bytes(available),
                    ));
                    break;
                }
                Err(_) => {
                    self.stop(format!("Encoding stopped: free space for {label} could not be checked. Check the drive connection and restart unfinished work. Completed videos are retained."));
                    break;
                }
                _ => {}
            }
        }
    }

    pub fn stop(&self, message: String) {
        if let Ok(mut error) = self.error.lock() {
            if error.is_none() {
                *error = Some(message);
            }
        }
        self.cancel.store(true, Ordering::Relaxed);
    }

    pub fn observe_error(&self, error: &AppError) -> bool {
        if is_space_error(error) {
            let reason = match error {
                AppError::StorageFull(message) => message.as_str(),
                _ => "Not enough free disk space for the source cache or output.",
            };
            self.stop(format!("Encoding stopped: {reason} Free space or change the local cache folder, then restart unfinished work. Completed videos are retained."));
            true
        } else {
            false
        }
    }

    pub fn error(&self) -> Option<String> {
        self.error.lock().ok().and_then(|error| error.clone())
    }

    pub fn progress(self: &Arc<Self>, callback: Option<ProgressCallback>) -> ProgressCallback {
        let guard = self.clone();
        Arc::new(move |progress| {
            guard.check();
            if let Some(callback) = &callback {
                callback(progress);
            }
        })
    }
}

pub(super) fn is_space_error(error: &AppError) -> bool {
    match error {
        AppError::StorageFull(_) => true,
        AppError::Io(error) => error.kind() == std::io::ErrorKind::StorageFull,
        // FFmpeg exposes these OS errors through stderr, not an IO error code.
        AppError::Internal(message) => {
            let message = message.to_ascii_lowercase();
            message.contains("no space left on device")
                || message.contains("there is not enough space on the disk")
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::super::worker::new_cancel_flag;
    use super::*;

    #[test]
    fn output_or_cache_reserve_stops_the_whole_run_and_retains_the_reason() {
        let cancel = new_cancel_flag();
        let guard = StorageGuard::new(
            cancel.clone(),
            vec![
                (PathBuf::from("cache"), "local working cache"),
                (PathBuf::from("output"), "archive output drive"),
            ],
        );
        guard.check_with(|path| {
            Ok(if path == Path::new("output") {
                RESERVE - 1
            } else {
                RESERVE * 2
            })
        });
        assert!(cancel.load(Ordering::Relaxed));
        assert!(guard.error().unwrap().contains("archive output drive"));
        guard.stop("later error".into());
        assert!(guard.error().unwrap().contains("archive output drive"));
    }

    #[test]
    fn sufficient_space_and_user_cancellation_do_not_invent_storage_failures() {
        let cancel = new_cancel_flag();
        let guard = StorageGuard::new(cancel.clone(), vec![(PathBuf::from("cache"), "cache")]);
        guard.check_with(|_| Ok(RESERVE));
        assert!(!cancel.load(Ordering::Relaxed));
        cancel.store(true, Ordering::Relaxed);
        guard.check_with(|_| panic!("cancelled runs must not keep checking drives"));
        assert!(guard.error().is_none());
    }

    #[test]
    fn recognizes_actual_space_errors_without_treating_codec_errors_as_disk_full() {
        assert!(is_space_error(&AppError::StorageFull(
            "cache capacity".into()
        )));
        assert!(is_space_error(&AppError::Io(std::io::Error::from(
            std::io::ErrorKind::StorageFull
        ))));
        assert!(is_space_error(&AppError::Internal(
            "ffmpeg: No space left on device".into()
        )));
        assert!(!is_space_error(&AppError::Internal(
            "unsupported codec".into()
        )));
    }
    #[test]
    fn reclaimed_speculation_can_restore_reserve_without_cancelling_foreground_work() {
        let cancel = new_cancel_flag();
        let reclaimed = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let guard = StorageGuard::new(cancel.clone(), vec![(PathBuf::from("cache"), "cache")]);
        let callback = reclaimed.clone();
        guard.set_recovery(Some(Arc::new(move || {
            callback.store(true, Ordering::Relaxed)
        })));
        guard.check_with(|_| {
            Ok(if reclaimed.load(Ordering::Relaxed) {
                RESERVE
            } else {
                RESERVE - 1
            })
        });
        assert!(reclaimed.load(Ordering::Relaxed));
        assert!(!cancel.load(Ordering::Relaxed));
        assert!(guard.error().is_none());
    }
}
