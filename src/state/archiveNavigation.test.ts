import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { currentArchive, openArchive, openArchiveCollection, openStoredArchive, readArchiveCollection } from "../ipc/archive";
import { scanFolder } from "../ipc/scanner";
import * as tripsIpc from "../ipc/trips";
import type { ScanResult, Trip } from "../types/model";
import { reloadArchive, restoreArchive, selectArchive, selectCollection, selectCollectionTrip, refreshCollection } from "./archiveNavigation";
import { useStore } from "./store";

vi.mock("../ipc/archive", () => ({ currentArchive: vi.fn(), openArchive: vi.fn(), openArchiveCollection: vi.fn(), openStoredArchive: vi.fn(), readArchiveCollection: vi.fn() }));
vi.mock("../ipc/scanner", async (original) => ({
  ...await original<typeof import("../ipc/scanner")>(), scanFolder: vi.fn(),
}));
const a = { root: "/archive/A", label: "A" };
const b = { root: "/archive/B", label: "B" };
const result = (id: string): ScanResult => ({ trips: [{ id, segments: [] } as unknown as Trip], errors: [] });
function deferred<T>() {
  let resolve!: (value: T) => void;
  let reject!: (error: Error) => void;
  const promise = new Promise<T>((yes, no) => { resolve = yes; reject = no; });
  return { promise, resolve, reject };
}
beforeEach(() => {
  vi.mocked(openArchive).mockReset();
  vi.mocked(openArchiveCollection).mockReset();
  vi.mocked(openStoredArchive).mockReset();
  vi.mocked(readArchiveCollection).mockReset();
  vi.mocked(currentArchive).mockReset();
  vi.mocked(scanFolder).mockReset();
  useStore.setState(useStore.getInitialState(), true);
  useStore.setState({
    mergeArchiveOnlyTrips: vi.fn().mockResolvedValue(undefined),
    refreshTripTagCounts: vi.fn().mockResolvedValue(undefined),
    refreshLibrarySummary: vi.fn().mockResolvedValue(undefined),
  });
});
afterEach(() => vi.restoreAllMocks());

it("clears the old library/player and scans the canonical newly selected directory once", async () => {
  useStore.getState().setCurrentArchive(a);
  useStore.setState({ trips: result("old").trips, loadedTripId: "old", selectedTripId: "old",
    activeSegmentId: "old-segment", isPlaying: true, tripGpsByTrip: { old: [] },
    libraryFirstLoadDone: true, status: "ready" });
  const opened = deferred<typeof b>();
  vi.mocked(openArchive).mockReturnValueOnce(opened.promise);
  const choice = selectArchive("/picked/B");
  expect(useStore.getState().status).toBe("loading");
  opened.resolve(b);
  await choice;
  expect(useStore.getState()).toMatchObject({ currentArchive: b, trips: [], loadedTripId: null,
    activeSegmentId: null, isPlaying: false, tripGpsByTrip: {}, libraryFirstLoadDone: false });
  const scanned = deferred<ScanResult>();
  vi.mocked(scanFolder).mockReturnValueOnce(scanned.promise);
  const first = reloadArchive();
  expect(reloadArchive()).toBe(first);
  expect(useStore.getState().status).toBe("loading");
  expect(scanFolder).toHaveBeenCalledExactlyOnceWith(b.root, expect.any(Function));
  scanned.resolve(result("new"));
  expect(await first).toBe(true);
  expect(useStore.getState().trips[0].id).toBe("new");
  expect(useStore.getState().status).toBe("ready");
});

for (const failure of [false, true]) {
  it(`ignores an old directory's late ${failure ? "error" : "result"} after switching`, async () => {
    useStore.getState().setCurrentArchive(a);
    const old = deferred<ScanResult>();
    vi.mocked(scanFolder).mockReturnValueOnce(old.promise).mockResolvedValueOnce(result("B"));
    const first = reloadArchive();
    vi.mocked(openArchive).mockResolvedValueOnce(b);
    await selectArchive(b.root);
    await reloadArchive();
    if (failure) old.reject(new Error("old drive offline"));
    else old.resolve(result("A"));
    expect(await first).toBe(false);
    expect(useStore.getState()).toMatchObject({ currentArchive: b, status: "ready", error: null });
    expect(useStore.getState().trips[0].id).toBe("B");
  });
}

it("refreshes even when the same directory is selected again", async () => {
  vi.mocked(openArchive).mockResolvedValue(b);
  vi.mocked(scanFolder).mockResolvedValueOnce(result("before")).mockResolvedValueOnce(result("added-video"));
  await selectArchive(b.root);
  await reloadArchive();
  await selectArchive(b.root);
  await reloadArchive();
  expect(scanFolder).toHaveBeenCalledTimes(2);
  expect(useStore.getState().trips[0].id).toBe("added-video");
});

it("rescans after an in-flight scan when an import has added files", async () => {
  useStore.getState().setCurrentArchive(b);
  const beforeImport = deferred<ScanResult>();
  vi.mocked(scanFolder).mockReturnValueOnce(beforeImport.promise).mockResolvedValueOnce(result("imported"));
  const initial = reloadArchive();
  const afterImport = reloadArchive({ fresh: true });
  beforeImport.resolve(result("before-import"));
  await initial;
  expect(await afterImport).toBe(true);
  expect(scanFolder).toHaveBeenCalledTimes(2);
  expect(useStore.getState().trips[0].id).toBe("imported");
});

it("restores the backend's remembered directory and reloads its files on startup", async () => {
  vi.mocked(currentArchive).mockResolvedValueOnce(b);
  vi.mocked(scanFolder).mockResolvedValueOnce(result("restored"));
  await restoreArchive();
  await reloadArchive();
  expect(useStore.getState().currentArchive).toEqual(b);
  expect(scanFolder).toHaveBeenCalledExactlyOnceWith(b.root, expect.any(Function));
});

it("does not let a delayed startup response overwrite a user's new selection", async () => {
  const startup = deferred<typeof a>();
  vi.mocked(currentArchive).mockReturnValueOnce(startup.promise);
  const restore = restoreArchive();
  vi.mocked(openArchive).mockResolvedValueOnce(b);
  await selectArchive(b.root);
  startup.resolve(a);
  await restore;
  expect(useStore.getState().currentArchive).toEqual(b);
});

it("serializes native opens so the newest choice is also the last persisted one", async () => {
  const old = deferred<typeof a>();
  vi.mocked(openArchive).mockReturnValueOnce(old.promise).mockResolvedValueOnce(b);
  const first = selectArchive(a.root);
  await Promise.resolve();
  const second = selectArchive(b.root);
  expect(openArchive).toHaveBeenCalledTimes(1);
  old.resolve(a);
  expect(await first).toBeNull();
  expect(await second).toEqual(b);
  expect(vi.mocked(openArchive).mock.calls).toEqual([[a.root], [b.root]]);
  expect(useStore.getState().currentArchive).toEqual(b);
});

it("reports a failed open without discarding the active directory", async () => {
  useStore.getState().setCurrentArchive(a);
  vi.mocked(openArchive).mockRejectedValueOnce(new Error("cannot save settings"));
  await expect(selectArchive(b.root)).rejects.toThrow("cannot save settings");
  expect(useStore.getState()).toMatchObject({ currentArchive: a, status: "error", error: "cannot save settings" });
});

it("ignores a previous archive's delayed archive-only trip list", async () => {
  const old = deferred<Trip[]>();
  vi.spyOn(tripsIpc, "listArchiveOnlyTrips").mockReturnValueOnce(old.promise);
  useStore.getState().setCurrentArchive(a);
  const pending = useStore.getInitialState().mergeArchiveOnlyTrips();
  useStore.getState().setCurrentArchive(b);
  useStore.setState({ trips: result("B").trips });
  old.resolve([{ ...result("old-archive-only").trips[0], archiveOnly: true }]);
  await pending;
  expect(useStore.getState().trips.map(t => t.id)).toEqual(["B"]);
});

it("does not dismiss the new folder's loading placeholder when old post-scan work finishes", async () => {
  const old = deferred<void>();
  useStore.setState({ mergeArchiveOnlyTrips: vi.fn().mockReturnValueOnce(old.promise) });
  useStore.getState().setCurrentArchive(a);
  useStore.getState().setScanResult(result("A"));
  useStore.getState().setCurrentArchive(b);
  old.resolve();
  await old.promise;
  expect(useStore.getState().libraryFirstLoadDone).toBe(false);
  expect(useStore.getState().trips).toEqual([]);
});

it("ignores late progress from a previous archive and never moves a file counter backwards", async () => {
  useStore.getState().setCurrentArchive(a);
  const old = deferred<ScanResult>();
  let notify!: NonNullable<Parameters<typeof scanFolder>[1]>;
  vi.mocked(scanFolder).mockImplementationOnce((_path, callback) => {
    notify = callback!;
    return old.promise;
  });
  const request = reloadArchive();
  notify({ phase: "metadata", completed: 4, total: 10, cached: 2 });
  notify({ phase: "metadata", completed: 2, total: 10, cached: 1 });
  expect(useStore.getState().archiveLoadProgress?.completed).toBe(4);
  vi.mocked(openArchive).mockResolvedValueOnce(b);
  await selectArchive(b.root);
  notify({ phase: "metadata", completed: 9, total: 10, cached: 8 });
  expect(useStore.getState().archiveLoadProgress).toBeNull();
  old.resolve(result("old"));
  expect(await request).toBe(false);
});

const catalog = (root: string) => ({
  root, label: "Collection", owners: [{ root: a.root, schemaVersion: 13, error: null }], trips: [],
});

it("opens nested archives as a collection without creating or scanning a parent archive", async () => {
  vi.mocked(openArchiveCollection).mockResolvedValue(catalog("/archive"));
  await selectCollection("/archive");
  expect(openArchive).not.toHaveBeenCalled();
  expect(scanFolder).not.toHaveBeenCalled();
  expect(useStore.getState()).toMatchObject({ collection: { root: "/archive" }, currentArchive: null, status: "ready" });
});

it("uses the existing creation flow only when there are no saved owners", async () => {
  vi.mocked(openArchiveCollection).mockResolvedValue({ ...catalog(b.root), owners: [] });
  vi.mocked(openArchive).mockResolvedValue(b);
  await selectCollection(b.root);
  expect(openArchive).toHaveBeenCalledExactlyOnceWith(b.root);
  expect(useStore.getState().collection).toBeNull();
});

it("activates the saved owner and trip ID without scanning or dropping the collection", async () => {
  useStore.setState({ collection: catalog("/archive") });
  vi.mocked(openStoredArchive).mockResolvedValue({ archive: a, result: result("saved") });
  await selectCollectionTrip({ ownerRoot: a.root, tripId: "saved" });
  expect(openStoredArchive).toHaveBeenCalledExactlyOnceWith({ ownerRoot: a.root, tripId: "saved" }, "/archive");
  expect(useStore.getState()).toMatchObject({ currentArchive: a, selectedTripId: "saved", collection: { root: "/archive" } });
  expect(scanFolder).not.toHaveBeenCalled();
});

it("does not confuse equal UUIDs from different owners", async () => {
  useStore.getState().setCurrentArchive(a);
  useStore.setState({ collection: catalog("/archive"), trips: result("same-id").trips });
  vi.mocked(openStoredArchive).mockResolvedValue({ archive: b, result: result("same-id") });
  await selectCollectionTrip({ ownerRoot: b.root, tripId: "same-id" });
  expect(openStoredArchive).toHaveBeenCalledOnce();
  expect(useStore.getState().currentArchive).toEqual(b);
});

it("discards a late catalog refresh after a different folder is selected", async () => {
  useStore.setState({ collection: catalog("/archive") });
  const old = deferred<ReturnType<typeof catalog>>();
  vi.mocked(readArchiveCollection).mockReturnValue(old.promise);
  const refresh = refreshCollection();
  vi.mocked(openArchive).mockResolvedValue(b);
  await selectArchive(b.root);
  old.resolve(catalog("/archive"));
  await refresh;
  expect(useStore.getState().collection).toBeNull();
  expect(useStore.getState().currentArchive).toEqual(b);
});

it("reloads restored saved rows without rescanning a normal archive", async () => {
  useStore.getState().setCurrentArchive(a);
  useStore.setState({ collection: null, trips: result("saved").trips, selectedTripId: "saved" });
  vi.mocked(openStoredArchive).mockResolvedValue({ archive: a, result: result("saved") });
  await selectCollectionTrip({ ownerRoot: a.root, tripId: "saved" }, { fresh: true });
  expect(openStoredArchive).toHaveBeenCalledExactlyOnceWith({ ownerRoot: a.root, tripId: "saved" }, a.root);
  expect(scanFolder).not.toHaveBeenCalled();
  expect(useStore.getState().collection).toBeNull();
});


it("reopens the selected owner after an explicit copy-back refresh without scanning", async () => {
  const saved = catalog("/archive");
  useStore.getState().setCurrentArchive(a);
  useStore.setState({ collection: saved, trips: result("saved").trips, selectedTripId: "saved" });
  vi.mocked(readArchiveCollection).mockResolvedValue(catalog("/archive"));
  vi.mocked(openStoredArchive).mockResolvedValue({ archive: { ...a }, result: result("saved") });
  await refreshCollection({ reopen: true });
  expect(readArchiveCollection).toHaveBeenCalledWith("/archive", true);
  expect(openStoredArchive).toHaveBeenCalledWith({ ownerRoot: a.root, tripId: "saved" }, "/archive");
  expect(useStore.getState().selectedTripId).toBe("saved");
  expect(scanFolder).not.toHaveBeenCalled();
});
