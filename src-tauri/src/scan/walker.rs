use std::path::{Path, PathBuf};
use walkdir::{DirEntry, WalkDir};

/// Accepted video container extensions. `.mp4` covers Wolf Box and Thinkware;
/// `.mov` covers Miltona (QuickTime container, still readable by the `mp4`
/// crate since QuickTime is ISO-BMFF's ancestor).
const VIDEO_EXTENSIONS: &[&str] = &["mp4", "mov"];

/// Decide whether to descend into a directory during the scan walk.
/// Skips:
/// - `Timelapses/` — our own pre-render output, written by
///   `timelapse::worker::resolve_output_root`. Filenames there are
///   `<trip_id>_<tier>_<channel>.mp4` and have no business being
///   parsed by the scanner.
/// - Any directory whose name starts with `.` — by convention these
///   are scratch / staging dirs (e.g. import's `.staging/`, the
///   timelapse worker's `.tmp/`) that should never appear as input.
///
/// Never skips the root the user pointed at, even if it happens to
/// match one of those rules — they explicitly asked us to look there.
fn should_skip_dir(entry: &DirEntry) -> bool {
    if !entry.file_type().is_dir() {
        return false;
    }
    if entry.depth() == 0 {
        return false;
    }
    let name = entry.file_name().to_string_lossy();
    name == "Timelapses" || name.starts_with('.')
}

pub fn find_video_files(root: &Path) -> Vec<PathBuf> {
    WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .filter_entry(|e| !should_skip_dir(e))
        .filter_map(|e| e.ok())
        .filter(|entry| entry.file_type().is_file())
        .filter_map(|entry| {
            let path = entry.into_path();
            match path.extension().and_then(|e| e.to_str()) {
                Some(ext)
                    if VIDEO_EXTENSIONS
                        .iter()
                        .any(|v| ext.eq_ignore_ascii_case(v)) =>
                {
                    Some(path)
                }
                _ => None,
            }
        })
        .collect()
}

/// Inventory must be complete before a scan may garbage-collect saved rows.
pub fn find_video_files_checked(root: &Path) -> Result<Vec<PathBuf>, crate::error::AppError> {
    find_checked(root, false)
}

pub(crate) fn find_archive_inventory(root: &Path) -> Result<Vec<PathBuf>, crate::error::AppError> {
    find_checked(root, true)
}

fn find_checked(root: &Path, protect_nested: bool) -> Result<Vec<PathBuf>, crate::error::AppError> {
    let mut files = Vec::new();
    for entry in WalkDir::new(root).follow_links(false).into_iter().filter_entry(|e| !should_skip_dir(e)) {
        let entry = entry.map_err(|e| crate::error::AppError::Internal(format!("incomplete archive enumeration: {e}")))?;
        if protect_nested && entry.depth() > 0 && entry.file_type().is_dir() {
            match std::fs::symlink_metadata(entry.path().join(".tripviewer")) {
                Ok(_) => return Err(crate::error::AppError::Internal("A complete scan contains another saved archive. Open it as a collection and use Scan new recordings to preserve both inventories.".into())),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {},
                Err(error) => return Err(error.into()),
            }
        }
        if entry.file_type().is_file() && entry.path().extension().and_then(|x| x.to_str())
            .is_some_and(|ext| VIDEO_EXTENSIONS.iter().any(|v| ext.eq_ignore_ascii_case(v))) {
            files.push(entry.into_path());
        }
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn checked_inventory_rejects_unreadable_or_missing_roots() {
        let dir = tempfile::tempdir().unwrap();
        assert!(find_video_files_checked(&dir.path().join("missing")).is_err());
        fs::write(dir.path().join("clip.mp4"), b"x").unwrap();
        assert_eq!(find_video_files_checked(dir.path()).unwrap().len(), 1);
    }

    #[test]
    fn finds_mp4_and_mov_case_insensitively() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.mp4"), b"x").unwrap();
        fs::write(dir.path().join("b.MP4"), b"x").unwrap();
        fs::write(dir.path().join("c.mov"), b"x").unwrap();
        fs::write(dir.path().join("d.MOV"), b"x").unwrap();
        fs::write(dir.path().join("skip.avi"), b"x").unwrap();
        fs::write(dir.path().join("skip.txt"), b"x").unwrap();

        let found = find_video_files(dir.path());
        assert_eq!(found.len(), 4, "should pick up both .mp4 and .mov (any case)");
    }

    #[test]
    fn recurses_into_subdirs() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("sub")).unwrap();
        fs::write(dir.path().join("sub").join("deep.MOV"), b"x").unwrap();

        let found = find_video_files(dir.path());
        assert_eq!(found.len(), 1);
    }

    #[test]
    fn skips_timelapses_output_dir() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("Videos.mp4"), b"x").unwrap();
        fs::create_dir(dir.path().join("Timelapses")).unwrap();
        fs::write(
            dir.path().join("Timelapses").join("trip_8x_F.mp4"),
            b"x",
        )
        .unwrap();
        fs::write(
            dir.path().join("Timelapses").join("trip_16x_F.mp4"),
            b"x",
        )
        .unwrap();

        let found = find_video_files(dir.path());
        assert_eq!(
            found.len(),
            1,
            "Timelapses/ outputs should not be returned as scan input"
        );
        assert!(found[0].file_name().unwrap() == "Videos.mp4");
    }

    #[test]
    fn skips_dot_directories() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("real.mp4"), b"x").unwrap();
        fs::create_dir(dir.path().join(".staging")).unwrap();
        fs::write(dir.path().join(".staging").join("scratch.mp4"), b"x").unwrap();

        let found = find_video_files(dir.path());
        assert_eq!(found.len(), 1);
    }
}

#[cfg(test)]
mod nested_inventory_tests {
    #[test]
    fn full_inventory_refuses_to_replace_saved_child_archives() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join(".tripviewer")).unwrap();
        std::fs::create_dir_all(root.path().join("child/.tripviewer")).unwrap();
        std::fs::write(root.path().join("child/front.mp4"), b"media").unwrap();
        assert!(super::find_archive_inventory(root.path()).is_err());
        assert_eq!(super::find_video_files_checked(root.path()).unwrap().len(), 1);
        assert!(super::find_archive_inventory(&root.path().join("child")).is_ok());
    }
}
