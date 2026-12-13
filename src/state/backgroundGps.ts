import { useEffect, useRef } from "react";
import { configureBackgroundGps, prepareSavedTripGps } from "../ipc/gps";
import { usePreferences } from "../settings/preferences";
import { currentLibrarySession } from "./archiveNavigation";
import { prepareTripGps } from "./gpsPreparation";
import { useStore } from "./store";

interface Job {
  owner: string;
  trip: string;
  key: string;
}

/** One background request, no timers. Completed work is persisted by its real
 * owner. Selection promotes/rejoins the same native request through the IPC registry. */
export class BackgroundQueue {
  private root: string | null = null;
  private enabled = false;
  private session = -1;
  private generation = 0;
  private running = false;
  private transition: Promise<unknown> = Promise.resolve();
  private queue = new Map<string, Job>();
  private completed = new Set<string>();

  configure(root: string | null, enabled: boolean, session = -1) {
    if (root === this.root && enabled === this.enabled && session === this.session) {
      return;
    }
    this.session = session;
    const controlRoot = root ?? this.root;
    if (controlRoot) {
      // Await setting changes in order before dispatching new work. A late
      // disable must not cancel a newer request for the same folder.
      this.transition = this.transition.catch(() => {}).then(() =>
        configureBackgroundGps(controlRoot, enabled && root !== null),
      );
    }
    this.root = root;
    this.enabled = enabled;
    this.generation++;
    this.queue.clear();
    this.completed.clear();
  }

  update(jobs: Job[]) {
    if (!this.root || !this.enabled) return;
    this.queue.clear();
    for (const job of jobs) {
      if (!this.completed.has(job.key)) this.queue.set(job.key, job);
    }
    this.start();
  }

  private start() {
    if (this.running || !this.enabled || !this.root || this.queue.size === 0) return;
    this.running = true;
    const generation = this.generation;
    const root = this.root;
    void (async () => {
      await this.transition.catch(() => {});
      while (this.enabled && generation === this.generation && this.queue.size > 0) {
        const job = this.queue.values().next().value!;
        this.queue.delete(job.key);
        // Retry failed/skipped work after reopening the library or a source
        // descriptor change. Avoid polling unavailable stores.
        this.completed.add(job.key);
        try {
          await prepareSavedTripGps(job.trip, {
            archiveRoot: job.owner,
            scopeRoot: root,
          });
        } catch {
          // Selected work still reports its own precise error.
        }
      }
    })().finally(() => {
      this.running = false;
      this.start();
    });
  }
}

export function useBackgroundGps() {
  const collection = useStore((state) => state.collection);
  const archive = useStore((state) => state.currentArchive);
  const trips = useStore((state) => state.trips);
  const selectedId = useStore((state) => state.selectedTripId);
  const session = currentLibrarySession();
  const enabled = usePreferences().backgroundGps;
  const queue = useRef<BackgroundQueue | null>(null);
  if (!queue.current) queue.current = new BackgroundQueue();
  const root = collection?.root ?? archive?.root ?? null;
  useEffect(() => {
    queue.current!.configure(root, enabled, session);
    return () => queue.current!.configure(null, false);
  }, [root, enabled, session]);
  useEffect(() => {
    const current = useStore.getState();
    const trip = trips.find((trip) => trip.id === selectedId);
    if (archive && trip && current.currentArchive === archive && current.selectedTripId === selectedId
      && current.gpsPreparationByTrip[trip.id] !== "ready" && current.gpsPreparationByTrip[trip.id] !== "loading") {
      void prepareTripGps(trip).catch((error) => {
        if (useStore.getState().currentArchive === archive) useStore.getState().setError(String(error));
      });
    }
  }, [archive, trips, selectedId]);
  useEffect(() => {
    const jobs: Job[] = collection
      ? collection.trips.map((trip) => ({
          owner: trip.ownerRoot,
          trip: trip.tripId,
          key: JSON.stringify([
            trip.ownerRoot,
            trip.tripId,
            trip.startTime,
            trip.endTime,
            trip.segmentCount,
            collection.owners.find((owner) => owner.root === trip.ownerRoot)?.schemaVersion,
          ]),
        }))
      : archive
        ? trips.filter((trip) => trip.gpsSupported).map((trip) => ({
            owner: archive.root,
            trip: trip.id,
            key: JSON.stringify([
              archive.root,
              trip.id,
              trip.segments.map((segment) => segment.id),
            ]),
          }))
        : [];
    queue.current!.update(jobs);
  }, [collection, archive, trips, root, enabled, session]);
}
