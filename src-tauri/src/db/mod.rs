use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use rusqlite::Connection;

use crate::error::AppError;

mod extensions;
pub mod gps_segment_checkpoints;
pub mod manual_trip_merges;
pub(crate) mod migrations;
pub mod places;
pub mod segments;
pub mod settings;
pub mod tags;
pub mod timelapse_jobs;
pub mod trip_gps;

/// Bundles a per-archive SQLite connection with the archive root path it
/// applies to. Path columns in the DB are stored *relative* to this
/// root; all conversion goes through `crate::paths`. Callers continue to
/// use `db.lock()` exactly as before — the wrapper passes through to the
/// inner mutex via `Deref`-like accessor on the Arc.
pub struct DbHandleInner {
    conn: Mutex<Connection>,
    archive_root: PathBuf,
    view_scope: Option<PathBuf>,
}

impl DbHandleInner {
    pub fn lock(&self) -> std::sync::LockResult<MutexGuard<'_, Connection>> {
        self.conn.lock()
    }

    pub fn view_scope(&self) -> Option<&Path> {
        self.view_scope.as_deref()
    }

    pub fn archive_root(&self) -> &Path {
        &self.archive_root
    }
}

pub type DbHandle = Arc<DbHandleInner>;

/// Open the per-archive SQLite DB at `<archive_root>/.tripviewer/tripviewer.db`.
///
/// Not yet wired into startup — the legacy flow still calls
/// `open_at_path` to keep using `app_data_dir/tripviewer.db`. The
/// per-archive migration that's coming next switches startup to this
/// entry point once the user has confirmed an archive root.
#[allow(dead_code)]
/// Creates the directory if needed, applies migrations to head, and
/// returns a handle bundling the connection with the archive root.
///
/// Refuses to open an archive whose `user_version` is newer than the
/// migration head this build knows about (`AppError::ArchiveSchemaTooNew`)
/// — almost always means the user opened the archive with a newer Trip
/// Viewer release and is now back on an older one.
pub fn open(archive_root: &Path) -> Result<DbHandle, AppError> {
    let archive_root = dunce::canonicalize(archive_root).map_err(|e| {
        AppError::Internal(format!(
            "canonicalize archive root {}: {e}",
            archive_root.display()
        ))
    })?;
    let db_dir = archive_root.join(".tripviewer");
    std::fs::create_dir_all(&db_dir)?;
    let db_path = db_dir.join("tripviewer.db");
    open_at_path(&db_path, &archive_root)
}

/// A saved collection view keeps persistence at its original owner. Its scope
/// restricts displayed/queued trips; it never replaces the owner's inventory.
pub(crate) fn open_view(owner: &Path, scope: &Path) -> Result<DbHandle, AppError> {
    let scope = dunce::canonicalize(scope)?;
    let owner = dunce::canonicalize(owner)?;
    if !scope.starts_with(&owner) && !owner.starts_with(&scope) {
        return Err(AppError::Db("Archive view is outside its owner chain".into()));
    }
    let mut handle = open(&owner)?;
    Arc::get_mut(&mut handle)
        .ok_or_else(|| AppError::Internal("archive view handle is already shared".into()))?
        .view_scope = Some(scope);
    Ok(handle)
}

/// Lower-level open that takes an explicit DB file path *and* the
/// archive root the file should be associated with. Used by the
/// transitional startup flow that still opens the legacy DB at
/// `app_data_dir/tripviewer.db` until migration_v2 ships, and by tests.
/// New code should call `open(archive_root)` instead so the file path
/// stays in lockstep with the per-archive convention.
pub fn open_at_path(db_path: &Path, archive_root: &Path) -> Result<DbHandle, AppError> {
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut conn = Connection::open(db_path)?;

    // Known fork schemas 14..17 are converted losslessly to upstream schema
    // 13 plus archive-local extensions. Refuse anything newer before writing.
    let current_user_version: i32 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    let expected = 17; // Last published fork schema supported by the conversion.
    if current_user_version > expected {
        return Err(AppError::ArchiveSchemaTooNew {
            found: current_user_version,
            expected,
        });
    }

    // User bookmarks and core trip changes can share one transaction across
    // attached files. SQLite's super-journal makes that atomic only with
    // rollback journals, not WAL. Older applications can still open this DB.
    conn.busy_timeout(std::time::Duration::from_secs(5))?;
    conn.pragma_update(None, "journal_mode", "DELETE")?;
    conn.pragma_update(None, "synchronous", "FULL")?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    extensions::prepare(&mut conn, Some(db_path))?;

    Ok(Arc::new(DbHandleInner {
        conn: Mutex::new(conn),
        archive_root: archive_root.to_path_buf(),
        view_scope: None,
    }))
}

#[cfg(test)]
#[allow(dead_code)]
pub fn open_in_memory() -> Result<DbHandle, AppError> {
    open_in_memory_with_root(Path::new("/tmp/tripviewer-test-archive"))
}

#[cfg(test)]
#[allow(dead_code)]
pub fn open_in_memory_with_root(archive_root: &Path) -> Result<DbHandle, AppError> {
    let mut conn = Connection::open_in_memory()?;
    // Mirror open_at_path so FK cascades (e.g. trip_gps → trips) behave
    // identically in tests and production.
    conn.pragma_update(None, "foreign_keys", "ON")?;
    extensions::prepare(&mut conn, None)?;
    Ok(Arc::new(DbHandleInner {
        conn: Mutex::new(conn),
        archive_root: archive_root.to_path_buf(),
        view_scope: None,
    }))
}

/// Refuse unknown persisted shapes before preparing a relocated copy. Compare
/// columns with this build's migrations; SQL formatting is not schema identity.
pub(crate) fn relocation_reference() -> Result<Connection, AppError> {
    let mut conn = Connection::open_in_memory()?;
    migrations::apply(&mut conn)?;
    extensions::prepare(&mut conn, None)?;
    Ok(conn)
}
