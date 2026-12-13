import {
  currentArchive,
  openArchive,
  openArchiveCollection,
  openStoredArchive,
  readArchiveCollection,
  reconcileArchiveCollection,
  type ReconcileReport,
  type TripReference,
  type CurrentArchive,
} from "../ipc/archive";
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
const collectionScans = new Map<number, Promise<ReconcileReport | null>>();
let collectionScanQueue: Promise<unknown> = Promise.resolve();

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
    useStore.setState({ collection: null, collectionScan: null });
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
      if (info) await selectCollection(info.root);
      else useStore.getState().setCurrentArchive(null);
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

/** Show saved results first, then add new recordings without replacing inventories. */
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
    useStore.setState({ collection, collectionScan: null, status: "ready", libraryFirstLoadDone: true });
    await scanCollection();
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

export async function refreshCollection(options: { reopen?: boolean } = {}): Promise<boolean> {
  const collection = useStore.getState().collection;
  if (!collection || opening) return false;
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
    return true;
  }
  return false;
}


/** One additive scan per open session. Serialize metadata work and skip queued
 * folders that have already been replaced. Selection within the same library
 * keeps playing; completion updates the catalog without reopening the player. */
export function scanCollection(): Promise<ReconcileReport | null> {
  const collection = useStore.getState().collection;
  if (!collection || opening) return Promise.resolve(null);
  const session = librarySession;
  const active = () => librarySession === session
    && useStore.getState().collection?.root === collection.root;
  const pending = collectionScans.get(session);
  if (pending) return pending;

  useStore.setState({
    collectionScan: {
      root: collection.root,
      phase: "queued",
      report: null,
      error: null,
    },
  });
  const task = collectionScanQueue.catch(() => {}).then(async () => {
    if (!active()) return null;
    useStore.setState({
      collectionScan: {
        root: collection.root,
        phase: "scanning",
        report: null,
        error: null,
      },
    });
    let report: ReconcileReport | null = null;
    try {
      report = await reconcileArchiveCollection(collection.root);
      if (!active()) return null;
      const refreshed = await readArchiveCollection(collection.root);
      if (!active()) return null;
      useStore.setState({
        collection: refreshed,
        collectionScan: {
          root: collection.root,
          phase: "ready",
          report,
          error: null,
        },
      });
      return report;
    } catch (error) {
      if (active()) {
        useStore.setState({
          collectionScan: {
            root: collection.root,
            phase: "error",
            report,
            error: error instanceof Error ? error.message : String(error),
          },
        });
      }
      return null;
    }
  });
  collectionScans.set(session, task);
  collectionScanQueue = task;
  void task.finally(() => {
    if (collectionScans.get(session) === task) collectionScans.delete(session);
  }).catch(() => {});
  return task;
}

/** Explicit refresh also reopens returned stores before discovering new files. */
export async function updateCollection(): Promise<void> {
  const collection = useStore.getState().collection;
  if (!collection || opening) return;
  const session = librarySession;
  const refreshed = await refreshCollection({ reopen: true });
  if (refreshed && librarySession === session + 1
    && useStore.getState().collection?.root === collection.root) {
    await scanCollection();
  }
}
