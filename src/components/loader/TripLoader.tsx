import { useEffect, useState } from "react";
import { ArchiveFolderDialog } from "./ArchiveFolderDialog";
import { reloadArchive, selectCollection } from "../../state/archiveNavigation";
import { useStore } from "../../state/store";

/**
 * Sidebar archive/collection picker. Existing groups are reused; selecting
 * a collection also discovers new recordings additively. A folder without
 * saved stores uses the original archive creation flow.
 *
 * Collection discovery is owned by archiveNavigation. Automatic full scans
 * for newly created archives live in `useArchiveAutoScan`, which App calls
 * unconditionally: this component
 * is unmounted while the sidebar is collapsed, and the startup splash
 * waits for that scan, so it must not depend on the sidebar being open.
 */
export function useArchiveAutoScan() {
  const archive = useStore((s) => s.currentArchive);
  const collectionMode = useStore((s) => s.collection !== null);
  useEffect(() => {
    if (archive) {
      if (!collectionMode) void reloadArchive();
      void useStore.getState().refreshPlaces();
      void useStore.getState().refreshTimelapseJobs();
    }
  }, [archive, collectionMode]);
}

export function TripLoader() {
  const status = useStore((s) => s.status);
  const setError = useStore((s) => s.setError);
  const currentArchive = useStore((s) => s.currentArchive);
  const collection = useStore((s) => s.collection);
  const [discovering, setDiscovering] = useState(false);

  const [choosing, setChoosing] = useState(false);

  async function onPick(folder: string) {
    setChoosing(false);
    setDiscovering(true);
    try {
      await selectCollection(folder);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setDiscovering(false);
    }
  }

  const isLoading = status === "loading" || discovering;
  const display = discovering ? "Finding archives…" : isLoading
    ? collection ? "Opening saved trip…" : "Scanning…"
    : collection || currentArchive
      ? (collection ?? currentArchive)!.label
      : "Open archive…";

  return (
    <>
      {choosing && <ArchiveFolderDialog
        initialPath={collection?.root ?? currentArchive?.root}
        onChoose={(folder) => void onPick(folder)}
        onClose={() => setChoosing(false)}
      />}
      <button
        onClick={() => setChoosing(true)}
        disabled={isLoading}
        title={
          collection || currentArchive
            ? `Click to switch archive · current: ${(collection ?? currentArchive)!.root}`
            : "Pick your dashcam archive folder"
        }
        className="flex w-full items-center gap-2 rounded-md border border-neutral-800 bg-neutral-900 px-3 py-2 text-left text-xs text-neutral-300 transition-colors hover:border-neutral-700 hover:bg-neutral-800 disabled:cursor-not-allowed disabled:opacity-60"
      >
        <span className="shrink-0 text-neutral-500" aria-hidden="true">
          📁
        </span>
        <span className="flex-1 truncate">{display}</span>
        <span className="shrink-0 text-neutral-500" aria-hidden="true">
          ▾
        </span>
      </button>
      {collection && currentArchive && collection.root !== currentArchive.root && (
        <details className="mt-1 text-xs text-neutral-500">
          <summary>Archive storage outside this folder</summary>
          <p className="mt-1 break-all">Database: {currentArchive.root}/.tripviewer/tripviewer.db</p>
          <p className="break-all">New timelapses: {currentArchive.root}/Timelapses</p>
          <p className="mt-1">The selected folder remains the viewing scope. Keep this archive's data when copying recordings.</p>
        </details>
      )}
    </>
  );
}
