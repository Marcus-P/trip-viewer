use crate::app_settings::AppSettingsHandle;
use crate::error::AppError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum MapFollowingMargin {
    Close,
    #[default]
    Medium,
    Far,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum MapFollowingResume {
    #[default]
    Never,
    After10,
    After20,
    After30,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct MapFollowing {
    pub margin: MapFollowingMargin,
    pub resume: MapFollowingResume,
}

#[tauri::command]
pub fn get_map_following(settings: tauri::State<'_, AppSettingsHandle>) -> MapFollowing {
    settings.read().map_following
}

#[tauri::command]
pub fn set_map_following(
    value: MapFollowing,
    settings: tauri::State<'_, AppSettingsHandle>,
) -> Result<(), AppError> {
    settings.update(|settings| settings.map_following = value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn old_settings_keep_their_values_and_get_map_defaults() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join("settings.json"),
            r#"{"schema_version":1,"newest_trips_first":true,"last_archive":"/archive"}"#,
        )
        .unwrap();
        let settings = AppSettingsHandle::load(dir.path());
        let before = settings.read();
        assert_eq!(before.map_following.margin, MapFollowingMargin::Medium);
        assert_eq!(before.map_following.resume, MapFollowingResume::Never);

        settings
            .update(|settings| {
                settings.map_following = MapFollowing {
                    margin: MapFollowingMargin::Far,
                    resume: MapFollowingResume::After20,
                };
            })
            .unwrap();
        let reopened = AppSettingsHandle::load(dir.path()).read();
        assert!(reopened.newest_trips_first);
        assert_eq!(reopened.last_archive.as_deref(), Some("/archive"));
        assert_eq!(reopened.map_following.margin, MapFollowingMargin::Far);
        assert_eq!(reopened.map_following.resume, MapFollowingResume::After20);
    }

    #[test]
    fn partial_map_settings_get_defaults() {
        let saved: MapFollowing = serde_json::from_str(r#"{"margin":"close"}"#).unwrap();
        assert_eq!(saved.margin, MapFollowingMargin::Close);
        assert_eq!(saved.resume, MapFollowingResume::Never);
    }
}
