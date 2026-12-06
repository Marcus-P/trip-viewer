import type { ArchiveDiscovery } from "../../ipc/archive";

/** Boundary selection for the initial preview. Do not silently create a new
 * parent database when saved child archives already exist. Combined ownership
 * and conflict resolution must be implemented before offering that operation. */
export function ArchiveLocationsDialog({
  discovery,
  busy,
  onChoose,
  onClose,
}: {
  discovery: ArchiveDiscovery;
  busy: boolean;
  onChoose: (path: string) => void;
  onClose: () => void;
}) {
  const locations = discovery.ancestor
    ? [discovery.ancestor, ...discovery.owners]
    : discovery.owners;
  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4">
      <section role="dialog" aria-modal="true" aria-labelledby="archive-locations-title" className="w-full max-w-xl rounded-lg border border-neutral-700 bg-neutral-900 p-5 text-neutral-200">
        <h2 id="archive-locations-title" className="text-lg font-semibold">Existing archives</h2>
        <p className="mt-2 text-sm text-neutral-400">
          Choose a saved archive to reuse its data. This preview opens one archive
          at a time; it does not yet combine nested archives into one library.
        </p>
        <ul className="mt-4 max-h-80 space-y-2 overflow-y-auto">
          {locations.map((location) => {
            const root = location.root.replace(/\\/g, "/");
            const scope = discovery.scope.replace(/\\/g, "/");
            const label = root === scope
              ? "Selected folder"
              : root.startsWith(`${scope}/`) ? root.slice(scope.length + 1) : root;
            const overlaps = discovery.owners.some((owner) =>
              owner.root !== location.root && owner.root.replace(/\\/g, "/").startsWith(`${root}/`),
            );
            const available = location.state === "databaseFound" && !overlaps;
            return (
              <li key={location.root}>
                <button
                  disabled={busy || !available}
                  onClick={() => onChoose(location.root)}
                  title={location.root}
                  className="w-full rounded border border-neutral-700 px-3 py-2 text-left text-sm hover:bg-neutral-800 disabled:cursor-not-allowed disabled:opacity-50"
                >
                  <span className="block break-all">{label}</span>
                  {!available && (
                    <span className="mt-1 block text-xs text-amber-300">
                      {overlaps ? "Overlapping archives require reconciliation before combined use." : "Saved archive is incomplete or unavailable."}
                    </span>
                  )}
                </button>
              </li>
            );
          })}
        </ul>
        <div className="mt-4 flex justify-end">
          <button autoFocus disabled={busy} onClick={onClose} className="rounded bg-neutral-700 px-4 py-2 text-sm hover:bg-neutral-600">Cancel</button>
        </div>
      </section>
    </div>
  );
}
