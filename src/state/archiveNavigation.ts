import { currentArchive, openArchive, openArchiveCollection, openStoredArchive, readArchiveCollection, type TripReference, type CurrentArchive } from "../ipc/archive";
import { resetGpsSession } from "../ipc/gps";
import { scanFolder } from "../ipc/scanner";
import { useStore } from "./store";

let selection = 0;
let librarySession = 0;
export function currentLibrarySession() { return librarySession; }
let opening = false;
let openQueue: Promise<unknown> = Promise.resolve();
const COLLECTION_KEY = "tripviewer.libraryRoot.v1";
function rememberCollection(root: string | null) {
  try {
    if (root) window.localStorage.setItem(COLLECTION_KEY, root);
    else window.localStorage.removeItem(COLLECTION_KEY);
  } catch {
    // An unavailable browser preference must not prevent archive access.
  }
}
const scans = new WeakMap<CurrentArchive, Promise<boolean>>();

/** Serialize native opens so the last choice also wins in settings.json. */
export async function selectArchive(path: string): Promise<CurrentArchive | null> {
  const request = ++selection;
  opening = true;
  useStore.setState({ error: null, status: "loading", archiveLoadProgress: { phase: "opening", completed: 0, total: null, cached: 0 } });
  const task = openQueue.then(() => request === selection ? openArchive(path) : null);
  openQueue = task.catch(() => undefined);
  try {
    const info = await task;
    if (request !== selection) return null;
    opening = false;
    librarySession++;
    resetGpsSession();
    rememberCollection(null);
    useStore.setState({ collection: null });
    useStore.getState().setCurrentArchive(info);
    return info;
  } catch (error) {
    if (request !== selection) return null;
    opening = false;
    useStore.getState().setError(error instanceof Error ? error.message : String(error));
    throw error;
  }
}

/** Startup must not overwrite a folder already selected by the user. */
export async function restoreArchive(): Promise<void> {
  const request = selection;
  const initial = useStore.getState().currentArchive;
  try {
    let root: string | null = null;
    try { root = window.localStorage.getItem(COLLECTION_KEY); } catch { /* No browser storage. */ }
    if (root && !opening) {
      await selectCollection(root);
      return;
    }
    const info = await currentArchive();
    if (request === selection && !opening && useStore.getState().currentArchive === initial) {
      useStore.getState().setCurrentArchive(info);
    }
  } catch (error) {
    if (request === selection && !opening && useStore.getState().currentArchive === initial) {
      useStore.getState().setError(error instanceof Error ? error.message : String(error));
    }
  }
}

/** One scan per active archive session; late results/errors are discarded. */
export function reloadArchive(options: { fresh?: boolean } = {}): Promise<boolean> {
  const archive = useStore.getState().currentArchive;
  if (!archive || opening) return Promise.resolve(false);
  const request = selection;
  const active = () => request === selection && useStore.getState().currentArchive === archive;
  const previous = scans.get(archive);
  if (previous) return options.fresh
    ? previous.then(() => active() ? reloadArchive() : false)
    : previous;
  useStore.setState({ error: null, status: "loading" });
  const task = (async () => {
    try {
      const result = await scanFolder(archive.root, (progress) => {
        if (!active()) return;
        const previous = useStore.getState().archiveLoadProgress;
        if (previous?.phase === progress.phase && progress.completed < previous.completed) return;
        useStore.setState({ archiveLoadProgress: progress });
      });
      if (!active()) return false;
      useStore.getState().setScanResult(result);
      return true;
    } catch (error) {
      if (active()) useStore.getState().setError(error instanceof Error ? error.message : String(error));
      return false;
    }
  })();
  scans.set(archive, task);
  void task.then(() => scans.delete(archive));
  return task;
}

/** Existing stores remain authoritative; choosing a collection never scans it. */
export async function selectCollection(path: string): Promise<void> {
  const request = ++selection;
  opening = true;
  useStore.setState({ error: null, status: "loading" });
  const task = openQueue.then(() => request === selection ? openArchiveCollection(path) : null);
  openQueue = task.catch(() => undefined);
  try {
    const collection = await task;
    if (!collection || request !== selection) return;
    opening = false;
    if (collection.owners.length === 0) {
      await selectArchive(path);
      return;
    }
    librarySession++;
    resetGpsSession();
    rememberCollection(collection.root);
    useStore.getState().setCurrentArchive(null);
    useStore.setState({ collection, status: "ready", libraryFirstLoadDone: true });
  } catch (error) {
    if (request === selection) {
      opening = false;
      useStore.getState().setError(error instanceof Error ? error.message : String(error));
    }
  }
}

/** Activate exactly one owner before invoking existing owner-local commands. */
export async function selectCollectionTrip(reference: TripReference, options: { fresh?: boolean } = {}): Promise<void> {
  const collection = useStore.getState().collection;
  const state = useStore.getState();
  const scope = collection?.root ?? state.currentArchive?.root;
  if (!scope) return;
  if (!options.fresh && state.currentArchive?.root === reference.ownerRoot && state.selectedTripId === reference.tripId) {
    return;
  }
  const request = ++selection;
  opening = true;
  useStore.setState({ error: null, status: "loading" });
  const task = openQueue.then(() => request === selection ? openStoredArchive(reference, scope) : null);
  openQueue = task.catch(() => undefined);
  try {
    const opened = await task;
    if (!opened || request !== selection) return;
    opening = false;
    useStore.getState().setCurrentArchive(opened.archive);
    useStore.getState().setScanResult(opened.result);
    useStore.getState().selectTrip(reference.tripId);
  } catch (error) {
    if (request === selection) {
      opening = false;
      useStore.getState().setError(error instanceof Error ? error.message : String(error));
    }
  }
}

export async function refreshCollection(options: { reopen?: boolean } = {}): Promise<void> {
  const collection = useStore.getState().collection;
  if (!collection || opening) return;
  const revision = selection;
  const previous = useStore.getState();
  const reference = previous.currentArchive && previous.selectedTripId
    ? { ownerRoot: previous.currentArchive.root, tripId: previous.selectedTripId }
    : null;
  const refreshed = await readArchiveCollection(collection.root, options.reopen ?? false);
  if (useStore.getState().collection === collection && selection === revision) {
    if (options.reopen) {
      librarySession++;
      resetGpsSession();
      // A file copied back over an open SQLite store may have a new identity.
      // Drop the old snapshot, reopen its owner, and never write it over the new one.
      useStore.getState().setCurrentArchive(null);
    }
    useStore.setState({ collection: refreshed });
    if (options.reopen && reference) {
      await selectCollectionTrip(reference, { fresh: true });
    }
  }
}
