//! Event-driven request priority and library-session cancellation. A running
//! segment finishes; the next boundary yields to newly selected foreground work.
use crate::error::AppError;
use std::cell::Cell;
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, OnceLock};

#[derive(Default)]
struct State {
    background_enabled: bool,
    preferred: Option<(PathBuf, String)>,
    scope: Option<PathBuf>,
    owners: HashSet<PathBuf>,
    generation: u64,
    next: u64,
    requests: BTreeMap<u64, Entry>,
}
struct Entry {
    owner: PathBuf,
    trip: String,
    generation: u64,
    foreground: bool,
    priority: u64,
}
#[derive(Default)]
struct Scheduler {
    state: Mutex<State>,
    changed: Condvar,
}
static SCHEDULER: OnceLock<Scheduler> = OnceLock::new();
thread_local! { static CURRENT: Cell<Option<u64>> = const { Cell::new(None) }; }
fn scheduler() -> &'static Scheduler {
    SCHEDULER.get_or_init(Scheduler::default)
}
fn cancelled() -> AppError {
    AppError::Internal("GPS library session changed or was cancelled".into())
}

pub(crate) fn activate(scope: Option<&Path>, owners: impl IntoIterator<Item = PathBuf>) {
    let scheduler = scheduler();
    if let Ok(mut state) = scheduler.state.lock() {
        state.generation += 1;
        state.preferred = None;
        state.scope = scope.map(Path::to_path_buf);
        state.owners = owners.into_iter().collect();
        scheduler.changed.notify_all();
    }
}

pub(crate) fn refresh(scope: &Path, owners: impl IntoIterator<Item = PathBuf>, restart: bool) {
    let scheduler = scheduler();
    if let Ok(mut state) = scheduler.state.lock() {
        if state.scope.as_deref() == Some(scope) {
            if restart {
                state.generation += 1;
                state.preferred = None;
            }
            state.owners = owners.into_iter().collect();
            scheduler.changed.notify_all();
        }
    }
}

pub(crate) fn permits(scope: &Path, owner: &Path) -> bool {
    scheduler()
        .state
        .lock()
        .is_ok_and(|state| state.scope.as_deref() == Some(scope) && state.owners.contains(owner))
}

pub(crate) fn promote(scope: &Path, owner: &Path, trip: &str) {
    let scheduler = scheduler();
    if let Ok(mut state) = scheduler.state.lock() {
        if state.scope.as_deref() != Some(scope) {
            return;
        }
        state.preferred = Some((owner.to_path_buf(), trip.to_owned()));
        state.next += 1;
        let priority = state.next;
        let generation = state.generation;
        for entry in state.requests.values_mut().filter(|entry| {
            entry.owner == owner && entry.trip == trip && entry.generation == generation
        }) {
            entry.foreground = true;
            entry.priority = priority;
        }
        scheduler.changed.notify_all();
    }
}

struct Request {
    id: u64,
    previous: Option<u64>,
}
impl Drop for Request {
    fn drop(&mut self) {
        CURRENT.with(|current| current.set(self.previous));
        let scheduler = scheduler();
        if let Ok(mut state) = scheduler.state.lock() {
            state.requests.remove(&self.id);
            scheduler.changed.notify_all();
        }
    }
}

pub(super) fn generation() -> Result<u64, AppError> {
    scheduler()
        .state
        .lock()
        .map(|state| state.generation)
        .map_err(|_| cancelled())
}

pub(super) fn run<T>(
    db: &crate::db::DbHandle,
    trip: &str,
    background: bool,
    expected_generation: u64,
    work: impl FnOnce() -> Result<T, AppError>,
) -> Result<T, AppError> {
    let scheduler = scheduler();
    let mut state = scheduler.state.lock().map_err(|_| cancelled())?;
    if state.generation != expected_generation {
        return Err(cancelled());
    }
    let scope = db.view_scope().unwrap_or(db.archive_root());
    if state.scope.is_none() && state.generation == 0 {
        state.scope = Some(scope.to_path_buf());
        state.owners.insert(db.archive_root().to_path_buf());
    }
    if state.scope.as_deref() != Some(scope) || !state.owners.contains(db.archive_root()) {
        return Err(cancelled());
    }
    if background
        && !state.background_enabled
        && !state
            .preferred
            .as_ref()
            .is_some_and(|(owner, selected)| owner == db.archive_root() && selected == trip)
    {
        return Err(cancelled());
    }
    state.next += 1;
    let id = state.next;
    let generation = state.generation;
    let selected = state
        .preferred
        .as_ref()
        .is_some_and(|(owner, selected)| owner == db.archive_root() && selected == trip);
    state.requests.insert(
        id,
        Entry {
            owner: db.archive_root().to_path_buf(),
            trip: trip.into(),
            generation,
            foreground: !background || selected,
            priority: id,
        },
    );
    drop(state);
    let previous = CURRENT.with(|current| current.replace(Some(id)));
    let _request = Request { id, previous };
    segment_boundary()?;
    let result = work()?;
    check_current()?;
    Ok(result)
}

fn valid(state: &State, entry: &Entry) -> bool {
    entry.generation == state.generation && state.owners.contains(&entry.owner)
}

pub(super) fn check_current() -> Result<(), AppError> {
    let Some(id) = CURRENT.with(Cell::get) else {
        return Ok(());
    };
    let state = scheduler().state.lock().map_err(|_| cancelled())?;
    if state
        .requests
        .get(&id)
        .is_some_and(|entry| valid(&state, entry))
    {
        Ok(())
    } else {
        Err(cancelled())
    }
}

pub(super) fn segment_boundary() -> Result<(), AppError> {
    let Some(id) = CURRENT.with(Cell::get) else {
        return Ok(());
    };
    let scheduler = scheduler();
    let mut state = scheduler.state.lock().map_err(|_| cancelled())?;
    loop {
        if !state
            .requests
            .get(&id)
            .is_some_and(|entry| valid(&state, entry))
        {
            return Err(cancelled());
        }
        let selected = next_request(&state);
        if selected == Some(id) {
            return Ok(());
        }
        state = scheduler.changed.wait(state).map_err(|_| cancelled())?;
    }
}

pub(crate) fn configure_background(scope: &Path, enabled: bool) {
    let scheduler = scheduler();
    if let Ok(mut state) = scheduler.state.lock() {
        if state.scope.as_deref() == Some(scope) {
            state.background_enabled = enabled;
            if !enabled {
                state.requests.retain(|_, entry| entry.foreground);
            }
            scheduler.changed.notify_all();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newest_selection_preempts_background_and_previous_foreground_work() {
        let root = PathBuf::from("archive");
        let mut state = State {
            scope: Some(root.clone()),
            owners: [root.clone()].into(),
            generation: 1,
            ..State::default()
        };
        for (id, foreground) in [(1, false), (2, true), (3, true)] {
            state.requests.insert(
                id,
                Entry {
                    owner: root.clone(),
                    trip: id.to_string(),
                    generation: 1,
                    foreground,
                    priority: id,
                },
            );
        }
        assert_eq!(next_request(&state), Some(3));
        state.requests.remove(&3);
        assert_eq!(next_request(&state), Some(2));
        state.requests.remove(&2);
        assert_eq!(next_request(&state), Some(1));
        state.generation += 1;
        assert_eq!(next_request(&state), None);
    }

    #[test]
    fn a_library_change_cancels_at_the_next_boundary_without_reactivating_old_scope() {
        let folder = tempfile::tempdir().unwrap();
        let db = crate::db::open(folder.path()).unwrap();
        activate(Some(db.archive_root()), [db.archive_root().to_path_buf()]);
        let queued_generation = generation().unwrap();
        activate(Some(db.archive_root()), [db.archive_root().to_path_buf()]);
        assert!(run(&db, "trip", true, queued_generation, || Ok(())).is_err());
        configure_background(db.archive_root(), false);
        assert!(run(&db, "trip", true, generation().unwrap(), || Ok(())).is_err());
        configure_background(db.archive_root(), true);
        let (entered, ready) = std::sync::mpsc::channel();
        let (resume, next) = std::sync::mpsc::channel();
        std::thread::scope(|scope| {
            let worker_db = db.clone();
            let worker = scope.spawn(move || {
                run(&worker_db, "trip", true, generation().unwrap(), || {
                    entered.send(()).unwrap();
                    next.recv().unwrap();
                    segment_boundary()
                })
            });
            ready
                .recv_timeout(std::time::Duration::from_secs(5))
                .unwrap();
            activate(None, []);
            resume.send(()).unwrap();
            assert!(worker.join().unwrap().is_err());
        });
        assert!(run(&db, "trip", true, generation().unwrap(), || Ok(())).is_err());
    }
}

fn next_request(state: &State) -> Option<u64> {
    if let Some((owner, trip)) = &state.preferred {
        if let Some((id, _)) = state
            .requests
            .iter()
            .find(|(_, entry)| valid(state, entry) && &entry.owner == owner && &entry.trip == trip)
        {
            return Some(*id);
        }
    }
    state
        .requests
        .iter()
        .filter(|(_, entry)| valid(&state, entry) && entry.foreground)
        .max_by_key(|(_, entry)| entry.priority)
        .map(|(id, _)| *id)
        .or_else(|| {
            state
                .requests
                .iter()
                .find(|(_, entry)| valid(&state, entry))
                .map(|(id, _)| *id)
        })
}
