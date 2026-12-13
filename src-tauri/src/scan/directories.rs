//! Presentation locations for already recognized media. These paths never
//! change segment identity, grouping, or the database inventory.

use std::path::Path;

/// Suppress VIOFO's technical Movie/RO levels only for a recognized filename
/// in that layout. Other camera/user layouts retain their actual directories.
pub(crate) fn recording_directory(path: &Path, archive_root: &Path) -> Option<String> {
    let mut directory = path.parent()?;
    let viofo = path
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(super::viofo::is_viofo_filename);
    if viofo {
        if directory
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.eq_ignore_ascii_case("RO"))
        {
            // The camera's RO directory remains part of its recording set
            // when the user has renamed Movie or copied its contents elsewhere.
            directory = directory.parent()?;
        }
        if directory
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.eq_ignore_ascii_case("Movie"))
        {
            directory = directory.parent()?;
        }
    }
    // A user may explicitly open Movie or RO. Presentation never escapes that
    // selected archive, even when the camera profile knows its parent layout.
    if !directory.starts_with(archive_root) {
        directory = archive_root;
    }
    let relative = directory.strip_prefix(archive_root).ok()?;
    Some(relative.to_string_lossy().replace('\\', "/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compresses_known_media_containers_but_preserves_user_groups() {
        let root = Path::new("archive");
        for path in [
            "archive/Camera-A/Group/Movie/2026_0101_120000_F.MP4",
            "archive/Camera-A/Group/Movie/RO/2026_0101_120000_001PF.MP4",
            "archive/Camera-A/Group/RO/2026_0101_120000_F.MP4",
            "archive/Camera-A/Group/ro/2026_0101_120000_001PF.MP4",
        ] {
            assert_eq!(
                recording_directory(Path::new(path), root).as_deref(),
                Some("Camera-A/Group")
            );
        }
        assert_eq!(
            recording_directory(Path::new("archive/Group/Movie/other.mp4"), root).as_deref(),
            Some("Group/Movie")
        );
        assert_eq!(
            recording_directory(
                Path::new("archive/Group/Custom/2026_0101_120000_F.MP4"),
                root
            )
            .as_deref(),
            Some("Group/Custom")
        );
    }

    #[test]
    fn unrelated_ro_folders_and_similar_names_keep_their_actual_directory() {
        let root = Path::new("archive");
        assert_eq!(
            recording_directory(Path::new("archive/Group/RO/other.mp4"), root).as_deref(),
            Some("Group/RO")
        );
        assert_eq!(
            recording_directory(Path::new("archive/Group/ROAD/2026_0101_120000_F.MP4"), root)
                .as_deref(),
            Some("Group/ROAD")
        );
        assert_eq!(
            recording_directory(
                Path::new("archive/Group/RO/2026_0101_120000_F.MP4"),
                Path::new("archive/Group/RO")
            )
            .as_deref(),
            Some("")
        );
    }

    #[test]
    fn explicitly_opened_media_container_remains_the_view_root() {
        let path = Path::new("archive/Group/Movie/RO/2026_0101_120000_F.MP4");
        assert_eq!(
            recording_directory(path, Path::new("archive/Group/Movie/RO")).as_deref(),
            Some("")
        );
    }
}
