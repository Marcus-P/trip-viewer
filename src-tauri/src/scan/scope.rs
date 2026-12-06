//! Scope validation for scans that reconcile the complete archive inventory.

use std::io;
use std::path::{Path, PathBuf};

/// A subtree is a view, not evidence that the owner's other files disappeared.
/// Until scoped persistence is available, only a full-root scan may reach
/// `persist_and_gc`. Validate before probing metadata or flushing caches.
pub(super) fn complete_scan_root(path: &Path, archive_root: &Path) -> io::Result<PathBuf> {
    let root = dunce::canonicalize(path)?;
    let owner = dunce::canonicalize(archive_root)?;
    if root != owner || !root.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "A complete archive scan must use the active archive root. Folder views must not replace its inventory.",
        ));
    }
    Ok(root)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_the_complete_owner_scope() {
        let directory = tempfile::tempdir().unwrap();
        assert_eq!(
            complete_scan_root(directory.path(), directory.path()).unwrap(),
            dunce::canonicalize(directory.path()).unwrap(),
        );
    }

    #[test]
    fn rejects_partial_and_previous_archive_scans_before_any_write() {
        let directory = tempfile::tempdir().unwrap();
        let owner = directory.path().join("archive");
        let partial = owner.join("Movie");
        let previous = directory.path().join("archive-old");
        std::fs::create_dir_all(&partial).unwrap();
        std::fs::create_dir_all(&previous).unwrap();
        for path in [&partial, &previous, directory.path()] {
            assert!(complete_scan_root(path, &owner).is_err());
        }
    }
}
