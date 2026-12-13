import { prepareTripGps } from "../../state/gpsPreparation";
import { canUndoTripMerge, undoTripMerge } from "../../ipc/trips";
import { selectCollectionTrip } from "../../state/archiveNavigation";
import type { CatalogTrip } from "../../ipc/archive";
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import clsx from "clsx";
import { useStore } from "../../state/store";
import type { Trip } from "../../types/model";
import { DeleteOriginalsDialog } from "../review/DeleteOriginalsDialog";
import { DeleteTripDialog } from "../review/DeleteTripDialog";

interface Props {
  trip: Trip;
  /** Visual style. "kebab" renders a vertical-dots button (sidebar);
   *  "icon" renders a slightly bigger square (table cells). */
  variant?: "kebab" | "icon";
}

/**
 * Per-trip kebab menu surfacing the two trip-level delete actions:
 * "Delete originals…" (trash sources, keep timelapse archive) and
 * "Delete trip…" (trash everything). Hides "Delete originals…" when
 * the trip is already archive-only since there's nothing to delete.
 */
export function TripActionsMenu({ trip, variant = "kebab" }: Props) {
  const [open, setOpen] = useState(false);
  const [showDeleteOriginals, setShowDeleteOriginals] = useState(false);
  const [showDeleteTrip, setShowDeleteTrip] = useState(false);
  const [busy, setBusy] = useState(false);
  const [undoAvailable, setUndoAvailable] = useState(false);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);
  // When the trip row sits near the bottom of the viewport, dropping the
  // popover down would paint it below the window. Flip it above the button
  // in that case (decided on open from the button's measured position).
  const [dropUp, setDropUp] = useState(false);
  const menuRef = useRef<HTMLDivElement>(null);
  const buttonRef = useRef<HTMLButtonElement>(null);

  const collection = useStore((s) => s.collection);
  const owner = useStore((s) => s.currentArchive?.root);
  const isPartial = (entries: CatalogTrip[]): boolean => entries.some((entry) =>
    (entry.ownerRoot === owner && entry.tripId === trip.id && entry.partial) || entry.otherVersions.some((version) => version.ownerRoot === owner && version.tripId === trip.id && version.partial) || isPartial(entry.containedTrips),
  );
  const deleteOriginalsForTrip = useStore((s) => s.deleteOriginalsForTrip);
  const deleteTripCompletely = useStore((s) => s.deleteTripCompletely);

  useEffect(() => {
    let active = true;
    setUndoAvailable(false);
    if (open && owner) {
      void canUndoTripMerge(trip.id, owner).then((available) => {
        if (active) setUndoAvailable(available);
      }).catch(() => { /* An unproven receipt must not offer undo. */ });
    }
    return () => { active = false; };
  }, [open, owner, trip.id]);

  async function onUndoMerge() {
    if (!owner) return;
    setBusy(true);
    setErrorMessage(null);
    const previous = useStore.getState();
    const previousArchive = previous.currentArchive;
    const previousSelection = previous.selectedTripId;
    try {
      await undoTripMerge(trip.id, owner);
      const current = useStore.getState();
      if (current.currentArchive === previousArchive && current.selectedTripId === previousSelection) {
        await selectCollectionTrip({ ownerRoot: owner, tripId: previousSelection ?? trip.id }, { fresh: true });
        const selected = useStore.getState().trips.find((trip) => trip.id === useStore.getState().selectedTripId);
        if (selected) void prepareTripGps(selected).catch((error) => useStore.getState().setError(String(error)));
      }
      setOpen(false);
      setUndoAvailable(false);
    } catch (error) {
      setErrorMessage(error instanceof Error ? error.message : String(error));
    } finally { setBusy(false); }
  }

  // Close popover on outside click. Pointerdown so it races ahead of
  // re-renders triggered by inner clicks.
  useEffect(() => {
    if (!open) return;
    function onPointer(e: PointerEvent) {
      if (!menuRef.current) return;
      if (!(e.target instanceof Node)) return;
      if (menuRef.current.contains(e.target)) return;
      setOpen(false);
    }
    document.addEventListener("pointerdown", onPointer);
    return () => document.removeEventListener("pointerdown", onPointer);
  }, [open]);

  // Choose drop direction before paint so the menu never flashes in the
  // wrong place. ~180px covers the tallest variant (three two-line items).
  useLayoutEffect(() => {
    if (!open) return;
    const btn = buttonRef.current;
    if (!btn) return;
    const rect = btn.getBoundingClientRect();
    const estimatedMenuHeight = 180;
    const spaceBelow = window.innerHeight - rect.bottom;
    setDropUp(spaceBelow < estimatedMenuHeight && rect.top > spaceBelow);
  }, [open]);

  const archive = trip.archiveOnly === true;

  async function onConfirmDeleteOriginals() {
    setBusy(true);
    setErrorMessage(null);
    try {
      const report = await deleteOriginalsForTrip(trip.id);
      if (report.failures.length > 0) {
        setErrorMessage(
          report.failures.length === 1
            ? `Failed: ${report.failures[0].message}`
            : `${report.failures.length} files could not be moved to trash`,
        );
        // Don't auto-close on partial failure — user needs to see what
        // happened. They can dismiss with Cancel.
        return;
      }
      setShowDeleteOriginals(false);
    } catch (e) {
      setErrorMessage(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  }

  async function onConfirmDeleteTrip() {
    setBusy(true);
    setErrorMessage(null);
    try {
      const report = await deleteTripCompletely(trip.id);
      if (report.failures.length > 0) {
        setErrorMessage(
          report.failures.length === 1
            ? `Failed: ${report.failures[0].message}`
            : `${report.failures.length} files could not be moved to trash`,
        );
        // Trip rows are removed even on partial file-trash failure
        // (the store action only removes them when tripRemoved=true,
        // which the backend sets after the DB transaction commits).
        // So the dialog stays open to surface the failure list, but
        // the trip is already gone from the sidebar.
        return;
      }
      setShowDeleteTrip(false);
    } catch (e) {
      setErrorMessage(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  }

  if (collection && isPartial(collection.trips)) return null;

  return (
    <>
      <div ref={menuRef} className="relative inline-block">
        <button
          ref={buttonRef}
          onClick={(e) => {
            e.stopPropagation();
            setOpen((o) => !o);
          }}
          className={clsx(
            "flex items-center justify-center rounded text-neutral-400 hover:bg-neutral-700 hover:text-neutral-100",
            variant === "kebab" ? "h-6 w-6 text-base" : "h-7 w-7 text-base",
          )}
          aria-label="Trip actions"
          title="Trip actions"
        >
          ⋮
        </button>
        {open && (
          <div
            className={clsx(
              "absolute right-0 z-20 min-w-[12rem] rounded-md border border-neutral-700 bg-neutral-900 py-1 shadow-lg",
              dropUp ? "bottom-full mb-1" : "top-full mt-1",
            )}
            onClick={(e) => e.stopPropagation()}
          >
            {undoAvailable && <button disabled={busy}
              className="block w-full px-3 py-1.5 text-left text-sm text-neutral-200 hover:bg-neutral-800 disabled:opacity-50"
              onClick={() => void onUndoMerge()}>Undo trip merge</button>}
            {errorMessage && <p role="alert" className="px-3 py-1.5 text-xs text-red-300">{errorMessage}</p>}
            {!archive && (
              <button disabled={busy}
                onClick={() => {
                  setOpen(false);
                  setErrorMessage(null);
                  setShowDeleteOriginals(true);
                }}
                className="block w-full px-3 py-1.5 text-left text-sm text-neutral-200 hover:bg-neutral-800"
              >
                Delete originals…
                <div className="text-[11px] text-neutral-500">
                  Keep the timelapse archive
                </div>
              </button>
            )}
            <button disabled={busy}
              onClick={() => {
                setOpen(false);
                setErrorMessage(null);
                setShowDeleteTrip(true);
              }}
              className="block w-full px-3 py-1.5 text-left text-sm text-red-300 hover:bg-neutral-800"
            >
              Delete trip…
              <div className="text-[11px] text-neutral-500">
                Originals and timelapse archive
              </div>
            </button>
          </div>
        )}
      </div>

      {showDeleteOriginals && (
        <DeleteOriginalsDialog
          trip={trip}
          busy={busy}
          errorMessage={errorMessage}
          onCancel={() => {
            if (!busy) setShowDeleteOriginals(false);
          }}
          onConfirm={() => void onConfirmDeleteOriginals()}
        />
      )}
      {showDeleteTrip && (
        <DeleteTripDialog
          trip={trip}
          busy={busy}
          errorMessage={errorMessage}
          onCancel={() => {
            if (!busy) setShowDeleteTrip(false);
          }}
          onConfirm={() => void onConfirmDeleteTrip()}
        />
      )}
    </>
  );
}
