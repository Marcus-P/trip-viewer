import { useEffect, useRef, useState, type ReactNode } from "react";
import { reconcileArchiveCollection, type ReconcileReport, type CatalogTrip, type SavedTripVersion } from "../../ipc/archive";
import { savePreferences, usePreferences } from "../../settings/preferences";
import { refreshCollection, selectCollection, selectCollectionTrip } from "../../state/archiveNavigation";
import { prepareTripGps } from "../../state/gpsPreparation";
import { useStore } from "../../state/store";
import type { Trip } from "../../types/model";
import { formatBytes, formatTripStart } from "../../utils/format";

interface Folder {
  name: string;
  path: string;
  trips: CatalogTrip[];
  children: Map<string, Folder>;
}

/** A view over references, never fabricated runtime trips or cross-store IDs. */
export function CollectionTripList({ renderTrip }: { renderTrip: (trip: Trip) => ReactNode }) {
  const collection = useStore((s) => s.collection)!;
  const archive = useStore((s) => s.currentArchive);
  const trips = useStore((s) => s.trips);
  const status = useStore((s) => s.status);
  const preferences = usePreferences();
  const [refreshing, setRefreshing] = useState(false);
  const [scanning, setScanning] = useState(false);
  const [reconciled, setReconciled] = useState<ReconcileReport | null>(null);
  useEffect(() => { setReconciled(null); }, [collection.root]);

  const previousMembership = useRef<{ owner: string; signature: string } | null>(null);

  // Compare saved membership, not channel metadata or a new array from loading.
  // Activating a different owner must not re-index the whole collection again.
  useEffect(() => {
    if (!archive || trips.length === 0) {
      previousMembership.current = null;
      return;
    }
    const signature = JSON.stringify(trips.map((trip) => [
      trip.id,
      trip.segments.map((segment) => [segment.id, segment.durationS, segment.isTombstone, segment.isEvent]),
    ]));
    const previous = previousMembership.current;
    previousMembership.current = { owner: archive.root, signature };
    if (previous?.owner === archive.root && previous.signature !== signature) {
      void refreshCollection().catch(report);
    }
  }, [archive, trips]);

  async function scanNewRecordings() {
    const scope = collection.root;
    const current = useStore.getState();
    const activeOwner = current.currentArchive;
    const selected = current.selectedTripId;
    setScanning(true);
    try {
      const result = await reconcileArchiveCollection(scope);
      if (useStore.getState().collection?.root !== scope) return;
      setReconciled(result);
      if (activeOwner && selected && useStore.getState().currentArchive === activeOwner) {
        previousMembership.current = null;
        await selectCollectionTrip({ ownerRoot: activeOwner.root, tripId: selected }, { fresh: true });
      }
      await refreshCollection();
    } catch (error) { report(error); }
    finally { setScanning(false); }
  }

  async function activate(trip: CatalogTrip | SavedTripVersion) {
    if (trip.requiresFullArchive) {
      await selectCollection(trip.ownerRoot);
    }
    await selectCollectionTrip(trip);
    const state = useStore.getState();
    const selected = state.trips.find((candidate) => candidate.id === trip.tripId);
    if (state.currentArchive?.root === trip.ownerRoot && selected) {
      await prepareTripGps(selected);
    }
  }

  function report(error: unknown) {
    useStore.getState().setError(error instanceof Error ? error.message : String(error));
  }

  function row(trip: CatalogTrip): ReactNode {
    const key = JSON.stringify([trip.ownerRoot, trip.tripId]);
    const selectedVersion = trip.otherVersions.find((version) =>
      version.ownerRoot === archive?.root && version.tripId === useStore.getState().selectedTripId,
    );
    const displayed = selectedVersion ?? trip;
    const active = archive?.root === displayed.ownerRoot
      ? trips.find((candidate) => candidate.id === displayed.tripId)
      : undefined;
    return (
      <li key={key}>
        {active ? <ul>{renderTrip(active)}</ul> : (
          <button
            disabled={status === "loading" || trip.unresolvedPaths}
            onClick={() => void activate(trip).catch(report)}
            className="w-full rounded-md px-3 py-2 text-left text-sm text-neutral-300 hover:bg-neutral-800 disabled:opacity-50"
          >
            <div className="font-medium">{formatTripStart(trip.startTime)}</div>
            <div className="text-xs text-neutral-500">
              {trip.segmentCount} {trip.segmentCount === 1 ? "segment" : "segments"} · {Math.floor(trip.durationS / 60)}m {Math.round(trip.durationS % 60)}s · {formatBytes(trip.sizeBytes)}
              {trip.eventCount > 0 && <span className="ml-1 text-amber-400">· {trip.eventCount} protected</span>}
            </div>
            <div className="mt-1 flex flex-wrap gap-2 text-[10px]">
              {trip.timelapseCount > 0 && <span className="rounded bg-sky-900/60 px-1.5 py-0.5 text-sky-200">Timelapse {trip.timelapseCount}/9</span>}
              {trip.tagCount > 0 && <span className="text-neutral-400">{trip.tagCount} saved annotations</span>}
            </div>
            {trip.requiresFullArchive && <div className="text-xs text-amber-300">Open original archive to view this trip</div>}
            {trip.unresolvedPaths && <div className="text-xs text-amber-300">Stored source paths need reconciliation</div>}
          </button>
        )}
        {trip.manualMerge && <div className="px-3 text-xs text-neutral-500">Manually merged</div>}
        {trip.overlapConflict && <div className="px-3 text-xs text-amber-300">Overlapping saved grouping; no automatic choice</div>}
        {trip.containedTrips.length > 0 && (
          <details className="px-3 text-xs text-neutral-500">
            <summary className="cursor-pointer">Saved component trips ({trip.containedTrips.length})</summary>
            <p className="py-1">Annotations and rendered videos remain in each original archive.</p>
            <ul className="border-l border-neutral-800 pl-1">{trip.containedTrips.map(row)}</ul>
          </details>
        )}
        {trip.partial && <p className="px-3 py-1 text-[11px] text-neutral-500">
          Folder subset · existing results are reused. {" "}
          <button className="text-blue-400" onClick={() => void selectCollection(trip.ownerRoot).catch(report)}>Open complete archive</button>
        </p>}
        {trip.otherVersions.length > 0 && (
          <details className="px-3 text-xs text-neutral-500">
            <summary className="cursor-pointer">Same recordings in other archives ({trip.otherVersions.length})</summary>
            <p className="py-1">
              These versions retain their own annotations and results.
              Changes are not merged or overwritten automatically.
            </p>
            {trip.otherVersions.map((reference) => (
              <button
                key={JSON.stringify([reference.ownerRoot, reference.tripId])}
                disabled={status === "loading"}
                className="block w-full truncate py-1 text-left hover:text-white"
                title={reference.ownerRoot}
                onClick={() => void activate(reference).catch(report)}
              >
                {reference.requiresFullArchive && <span className="block text-amber-300">Open original archive</span>}
                <span className="block truncate">{reference.ownerRoot}</span>
                <span>{reference.timelapseCount} timelapses · {reference.tagCount} saved annotations</span>
              </button>
            ))}
          </details>
        )}
      </li>
    );
  }

  const root: Folder = { name: "", path: "", trips: [], children: new Map() };
  for (const trip of collection.trips) {
    let folder = root;
    for (const name of trip.folder.split("/").filter(Boolean)) {
      let child = folder.children.get(name);
      if (!child) {
        child = { name, path: `${folder.path}/${name}`, trips: [], children: new Map() };
        folder.children.set(name, child);
      }
      folder = child;
    }
    folder.trips.push(trip);
  }

  function folders(folder: Folder): ReactNode {
    return <ul className="flex flex-col gap-1">
      {folder.trips.map(row)}
      {[...folder.children.values()].sort((a, b) => a.name.localeCompare(b.name)).map((child) => (
        <li key={child.path}>
          <details open>
            <summary className="cursor-pointer rounded px-2 py-2 text-sm text-neutral-300 hover:bg-neutral-800">📁 {child.name}</summary>
            <div className="ml-3 border-l border-neutral-800 pl-1">{folders(child)}</div>
          </details>
        </li>
      ))}
    </ul>;
  }

  return <>
    <div className="mx-2 mt-2 text-xs text-neutral-500">
      {collection.trips.length} saved trips · {collection.owners.length} existing archives
      <button
        className="ml-2 text-blue-400 disabled:opacity-50"
        disabled={refreshing || scanning || status === "loading"}
        onClick={() => {
          setRefreshing(true);
          void refreshCollection({ reopen: true }).catch(report).finally(() => setRefreshing(false));
        }}
      >{refreshing ? "Refreshing…" : "Refresh"}</button>
    </div>
    <section className="mx-2 mt-3 rounded-md border border-neutral-700 bg-neutral-900 p-3"
      aria-label="Recording discovery" aria-busy={scanning}>
      <button
        type="button"
        className="w-full rounded-md bg-blue-600 px-3 py-2 text-sm font-medium text-white hover:bg-blue-500 disabled:cursor-wait disabled:opacity-50"
        disabled={refreshing || scanning || status === "loading"}
        onClick={() => void scanNewRecordings()}
      >
        {scanning ? "Scanning recordings…" : "Scan new recordings"}
      </button>
      <p className="mt-2 text-xs text-neutral-400">
        Search this folder and its subfolders for recordings. Existing saved groups and results are retained.
      </p>
      {scanning && <p role="status" className="mt-2 text-xs text-blue-300">
        Checking recordings and reading metadata for new files…
      </p>}
      {reconciled && <p role="status" className="mt-2 text-xs text-neutral-300">
        Added {reconciled.addedTrips} trips / {reconciled.addedSegments} segments; {reconciled.retainedSegments} saved segments retained.
      </p>}
      {reconciled?.issues.map((issue, index) => <p key={index} role="alert" className="mt-2 text-xs text-amber-300">{issue}</p>)}
    </section>
    {collection.owners.filter((owner) => owner.error).map((owner) => (
      <div key={owner.root} className="mx-2 mt-2 rounded bg-amber-950 p-2 text-xs text-amber-300">
        <div className="truncate" title={owner.root}>{owner.root}</div>{owner.error}
      </div>
    ))}
    <div className="mx-2 mt-2 flex rounded-md border border-neutral-800 p-0.5" role="group" aria-label="Library view">
      {(["trips", "folders"] as const).map((view) => (
        <button key={view} aria-pressed={preferences.sidebarView === view}
          onClick={() => savePreferences({ ...preferences, sidebarView: view })}
          className={`flex-1 rounded px-2 py-1 text-xs ${preferences.sidebarView === view ? "bg-neutral-700 text-white" : "text-neutral-400 hover:bg-neutral-800"}`}
        >{view === "trips" ? "Trips" : "Folders"}</button>
      ))}
    </div>
    <div className="overflow-y-auto py-2 pl-2 pr-4">
      {preferences.sidebarView === "folders" ? folders(root) : <ul className="flex flex-col gap-1">{collection.trips.map(row)}</ul>}
      {collection.trips.length === 0 && <p className="px-3 py-4 text-sm text-neutral-500">No saved trips found in this view. Use “Scan new recordings” above to find videos in this folder and its subfolders.</p>}
    </div>
  </>;
}
