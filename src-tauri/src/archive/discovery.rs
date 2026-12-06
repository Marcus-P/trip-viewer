//! Read-only discovery of archive boundaries.
//!
//! A boundary is a location, not permission to migrate or reconcile its
//! database. Even an unavailable store must keep its place in the inventory
//! so a caller cannot silently assign its recordings to another archive.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::Serialize;
use walkdir::WalkDir;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum StoreState {
    DatabaseFound,
    MissingDatabase,
    Unavailable,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLocation {
    /// Runtime locator only. Collection persistence must use relative paths.
    pub root: PathBuf,
    pub state: StoreState,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveDiscovery {
    pub scope: PathBuf,
    /// Nearest owner above the selected scope, if one exists.
    pub ancestor: Option<ArchiveLocation>,
    /// Includes an owner at the selected root and all nested boundaries.
    pub owners: Vec<ArchiveLocation>,
}

/// Distinguish an absent marker from an unreadable or unsafe store. Neither
/// discovery nor the UI may follow a linked `.tripviewer` or database file.
fn store_at(root: &Path) -> io::Result<Option<ArchiveLocation>> {
    let marker = root.join(".tripviewer");
    let metadata = match fs::symlink_metadata(&marker) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
            return Ok(Some(ArchiveLocation {
                root: root.to_path_buf(),
                state: StoreState::Unavailable,
            }));
        }
        Err(error) => return Err(error),
    };
    let state = if !metadata.file_type().is_dir() {
        StoreState::Unavailable
    } else {
        match fs::symlink_metadata(marker.join("tripviewer.db")) {
            Ok(database) if database.file_type().is_file() => StoreState::DatabaseFound,
            Ok(_) => StoreState::Unavailable,
            Err(error) if error.kind() == io::ErrorKind::NotFound => StoreState::MissingDatabase,
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                StoreState::Unavailable
            }
            Err(error) => return Err(error),
        }
    };
    Ok(Some(ArchiveLocation {
        root: root.to_path_buf(),
        state,
    }))
}

/// Enumerate completely or fail. No database is opened, created, migrated or
/// removed, and no media metadata is decoded. Completion is the end of the
/// filesystem walk, never an elapsed-time guess.
pub fn discover(scope: &Path) -> io::Result<ArchiveDiscovery> {
    let scope = dunce::canonicalize(scope)?;
    if !scope.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "archive scope must be a directory",
        ));
    }
    let mut ancestor = None;
    for parent in scope.ancestors().skip(1) {
        if let Some(owner) = store_at(parent)? {
            ancestor = Some(owner);
            break;
        }
    }

    let mut owners = Vec::new();
    let entries = WalkDir::new(&scope)
        .follow_links(false)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|entry| {
            if entry.depth() == 0 {
                return true;
            }
            let name = entry.file_name().to_string_lossy();
            !name.starts_with('.') && name != "Timelapses"
        });
    for entry in entries {
        let entry = entry.map_err(io::Error::other)?;
        if entry.file_type().is_dir() {
            if let Some(owner) = store_at(entry.path())? {
                owners.push(owner);
            }
        }
    }
    Ok(ArchiveDiscovery {
        scope,
        ancestor,
        owners,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn archive(root: &Path) {
        fs::create_dir_all(root.join(".tripviewer")).unwrap();
        // Discovery reports a location, not database/schema validity.
        fs::write(root.join(".tripviewer/tripviewer.db"), b"unchanged").unwrap();
    }

    #[test]
    fn discovers_nested_owners_without_replacing_either_store() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        archive(root);
        archive(&root.join("group/Movie"));
        let report = discover(root).unwrap();
        assert_eq!(report.owners.len(), 2);
        assert_eq!(report.owners[0].root, dunce::canonicalize(root).unwrap());
        assert_eq!(report.owners[1].state, StoreState::DatabaseFound);
        for owner in report.owners {
            assert_eq!(
                fs::read(owner.root.join(".tripviewer/tripviewer.db")).unwrap(),
                b"unchanged"
            );
            assert!(!owner
                .root
                .join(".tripviewer/archive-extras-v1.sqlite")
                .exists());
        }
    }

    #[test]
    fn child_scope_finds_nearest_ancestor_without_including_siblings() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        archive(root);
        archive(&root.join("group"));
        archive(&root.join("unrelated"));
        fs::create_dir_all(root.join("group/Movie/RO")).unwrap();
        let report = discover(&root.join("group/Movie")).unwrap();
        assert_eq!(
            report.ancestor.unwrap().root,
            dunce::canonicalize(root.join("group")).unwrap()
        );
        assert!(report.owners.is_empty());
        assert!(!root.join("group/Movie/.tripviewer").exists());
    }

    #[test]
    fn refresh_discovers_a_store_created_after_the_first_inventory() {
        let directory = tempfile::tempdir().unwrap();
        assert!(discover(directory.path()).unwrap().owners.is_empty());
        archive(&directory.path().join("later"));
        let report = discover(directory.path()).unwrap();
        assert_eq!(report.owners.len(), 1);
        assert!(report
            .scope
            .join("later/.tripviewer/tripviewer.db")
            .exists());
        assert!(!report.scope.join(".tripviewer").exists());
    }

    #[test]
    fn skips_internal_outputs_and_hidden_folders_but_keeps_media_subfolders() {
        let directory = tempfile::tempdir().unwrap();
        for name in ["Timelapses", ".scratch", "Movie", "Movie/RO"] {
            archive(&directory.path().join(name));
        }
        let report = discover(directory.path()).unwrap();
        assert_eq!(report.owners.len(), 2);
        assert!(report
            .owners
            .iter()
            .all(|owner| owner.root.starts_with(report.scope.join("Movie"))));
    }

    #[test]
    fn incomplete_store_is_a_boundary_rather_than_an_empty_new_archive() {
        let directory = tempfile::tempdir().unwrap();
        fs::create_dir(directory.path().join(".tripviewer")).unwrap();
        let report = discover(directory.path()).unwrap();
        assert_eq!(report.owners.len(), 1);
        assert_eq!(report.owners[0].state, StoreState::MissingDatabase);
        assert_eq!(
            fs::read_dir(directory.path().join(".tripviewer"))
                .unwrap()
                .count(),
            0
        );
    }

    #[test]
    fn invalid_scope_is_an_error_not_an_empty_complete_inventory() {
        let directory = tempfile::tempdir().unwrap();
        assert!(discover(&directory.path().join("missing")).is_err());
        fs::write(directory.path().join("file"), b"x").unwrap();
        assert!(discover(&directory.path().join("file")).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn does_not_follow_linked_stores_or_linked_recording_folders() {
        use std::os::unix::fs::symlink;

        let directory = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        archive(outside.path());
        symlink(outside.path(), directory.path().join("linked-group")).unwrap();
        symlink(
            outside.path().join(".tripviewer"),
            directory.path().join(".tripviewer"),
        )
        .unwrap();
        let report = discover(directory.path()).unwrap();
        assert_eq!(report.owners.len(), 1);
        assert_eq!(report.owners[0].state, StoreState::Unavailable);
        assert_eq!(
            fs::read(outside.path().join(".tripviewer/tripviewer.db")).unwrap(),
            b"unchanged"
        );
    }

    #[cfg(unix)]
    #[test]
    fn unreadable_subtree_does_not_produce_a_complete_inventory() {
        use std::os::unix::fs::PermissionsExt;

        let directory = tempfile::tempdir().unwrap();
        let hidden = directory.path().join("offline");
        fs::create_dir(&hidden).unwrap();
        fs::set_permissions(&hidden, fs::Permissions::from_mode(0o000)).unwrap();
        let access_denied = fs::read_dir(&hidden).is_err();
        let result = discover(directory.path());
        fs::set_permissions(&hidden, fs::Permissions::from_mode(0o700)).unwrap();
        // A privileged test runner may still enumerate mode 000 directories.
        if access_denied {
            assert!(result.is_err());
        }
    }
}
