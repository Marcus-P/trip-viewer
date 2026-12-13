//! Read-only, single-level navigation. Browsing never opens an archive DB.
use std::path::Path;

use serde::Serialize;

use super::discovery::{self, ArchiveLocation};
use crate::error::AppError;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderEntry {
    name: String,
    path: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderListing {
    path: String,
    parent: Option<String>,
    directories: Vec<FolderEntry>,
    stores: Vec<ArchiveLocation>,
}

pub fn list(path: &Path) -> Result<FolderListing, AppError> {
    let path = dunce::canonicalize(path)?;
    if !path.is_dir() {
        return Err(AppError::Internal("Choose an existing folder".into()));
    }
    let mut directories = Vec::new();
    for entry in std::fs::read_dir(&path)? {
        let entry = entry?;
        if entry.path().is_dir() {
            directories.push(FolderEntry {
                name: entry.file_name().to_string_lossy().into_owned(),
                path: entry.path().to_string_lossy().into_owned(),
            });
        }
    }
    directories.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then(a.name.cmp(&b.name)));
    let mut stores = Vec::new();
    for parent in path.ancestors() {
        if let Some(store) = discovery::store_at(parent)? {
            stores.push(store);
        }
    }
    Ok(FolderListing {
        parent: path.parent().map(|parent| parent.to_string_lossy().into_owned()),
        path: path.to_string_lossy().into_owned(),
        directories,
        stores,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_folder_and_existing_ancestor_are_distinct_and_unchanged() {
        let root = tempfile::tempdir().unwrap();
        let selected = root.path().join("recordings");
        std::fs::create_dir_all(selected.join("child")).unwrap();
        std::fs::create_dir(root.path().join(".tripviewer")).unwrap();
        let database = root.path().join(".tripviewer/tripviewer.db");
        std::fs::write(&database, b"unchanged").unwrap();
        std::fs::write(selected.join("document.pdf"), b"ignored").unwrap();
        let result = list(&selected).unwrap();
        assert_eq!(result.path, dunce::canonicalize(&selected).unwrap().to_string_lossy());
        assert_eq!(result.directories.len(), 1);
        assert_eq!(result.directories[0].name, "child");
        assert_eq!(result.stores.len(), 1);
        assert_eq!(result.stores[0].root, dunce::canonicalize(root.path()).unwrap());
        assert_eq!(std::fs::read(database).unwrap(), b"unchanged");
        assert!(!selected.join(".tripviewer").exists());
    }

    #[test]
    fn rejects_files_and_missing_folders_without_creating_anything() {
        let root = tempfile::tempdir().unwrap();
        let file = root.path().join("clip.mp4");
        std::fs::write(&file, b"unchanged").unwrap();
        assert!(list(&file).is_err());
        assert!(list(&root.path().join("missing")).is_err());
        assert!(!root.path().join("missing").exists());
    }
}
