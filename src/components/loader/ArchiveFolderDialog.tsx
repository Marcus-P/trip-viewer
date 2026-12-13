import { useEffect, useRef, useState } from "react";
import { browseArchiveFolder, type ArchiveFolderListing } from "../../ipc/archive";
import { pickFolder } from "../../ipc/dialog";

/** Confirmation uses the opened directory, never a highlighted child row. */
export function ArchiveFolderDialog({ initialPath, onChoose, onClose }: {
  initialPath?: string;
  onChoose: (path: string) => void;
  onClose: () => void;
}) {
  const [folder, setFolder] = useState<ArchiveFolderListing | null>(null);
  const [path, setPath] = useState(initialPath ?? "");
  const [selected, setSelected] = useState<string | null>(null);
  const [busy, setBusy] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const request = useRef(0);
  const pathInput = useRef<HTMLInputElement>(null);

  async function navigate(path?: string) {
    const token = ++request.current;
    setBusy(true);
    setError(null);
    try {
      const result = await browseArchiveFolder(path);
      if (token !== request.current) return;
      setFolder(result);
      setPath(result.path);
      setSelected(null);
    } catch (error) {
      if (token === request.current) setError(String(error));
    } finally {
      if (token === request.current) setBusy(false);
    }
  }

  useEffect(() => {
    void navigate(initialPath);
    pathInput.current?.focus();
    return () => { request.current++; };
  }, [initialPath]);

  useEffect(() => {
    function onKeyDown(event: KeyboardEvent) {
      if (event.key === "Escape") onClose();
      if (event.key !== "Tab") return;
      const controls = panel.current?.querySelectorAll<HTMLElement>("button:not(:disabled), input:not(:disabled)");
      const first = controls?.[0];
      const last = controls?.[controls.length - 1];
      if (!panel.current?.contains(document.activeElement)) {
        event.preventDefault();
        (event.shiftKey ? last : first)?.focus();
      } else if (event.shiftKey && document.activeElement === first) {
        event.preventDefault();
        last?.focus();
      } else if (!event.shiftKey && document.activeElement === last) {
        event.preventDefault();
        first?.focus();
      }
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [onClose]);
  const panel = useRef<HTMLElement>(null);

  async function browse() {
    try {
      const chosen = await pickFolder("Navigate to an archive folder", folder?.path ?? initialPath);
      if (chosen) await navigate(chosen);
    } catch (error) {
      setError(String(error));
    }
  }

  return (
    <div className="fixed inset-0 z-[5000] flex items-center justify-center bg-black/70 p-4">
      <section ref={panel} role="dialog" aria-modal="true" aria-labelledby="archive-folder-title" className="flex max-h-[calc(100vh-2rem)] w-full max-w-2xl flex-col overflow-y-auto rounded-lg border border-neutral-700 bg-neutral-900 p-5 text-neutral-200 shadow-2xl">
        <h2 id="archive-folder-title" className="text-base font-semibold">Open archive folder</h2>
        <form className="mt-3 flex gap-2" onSubmit={(event) => { event.preventDefault(); void navigate(path); }}>
          <input ref={pathInput} disabled={busy} aria-label="Folder path" value={path} onChange={(event) => setPath(event.target.value)} className="min-w-0 flex-1 rounded border border-neutral-700 bg-neutral-950 px-2 py-1 text-sm" />
          <button type="submit" disabled={busy || !path.trim()} className="rounded bg-neutral-700 px-3 py-1 text-sm disabled:opacity-50">Go</button>
          <button type="button" disabled={busy} onClick={() => void browse()} className="rounded bg-neutral-700 px-3 py-1 text-sm disabled:opacity-50">Browse…</button>
        </form>
        <div className="mt-3 flex gap-2 text-sm">
          <button disabled={busy || !folder?.parent} onClick={() => void navigate(folder!.parent!)} className="rounded bg-neutral-700 px-3 py-1 disabled:opacity-50">Up</button>
          <button disabled={busy} onClick={() => void navigate()} className="rounded bg-neutral-700 px-3 py-1 disabled:opacity-50">Home</button>
        </div>
        <p className="mt-3 text-xs text-neutral-400">Double-click a subfolder or select it and press Open subfolder. Highlighting it does not change the folder below.</p>
        <ul aria-label="Subfolders" aria-busy={busy} className="mt-2 min-h-24 max-h-56 overflow-y-auto rounded border border-neutral-700">
          {folder?.directories.map((entry) => (
            <li key={entry.path}>
              <button disabled={busy} aria-pressed={selected === entry.path} onClick={() => setSelected(entry.path)} onDoubleClick={() => void navigate(entry.path)} className={`w-full px-3 py-1 text-left text-sm hover:bg-neutral-700 ${selected === entry.path ? "bg-neutral-700" : ""}`}>
                📁 {entry.name}
              </button>
            </li>
          ))}
        </ul>
        <button disabled={busy || !selected} onClick={() => void navigate(selected!)} className="mt-2 self-start rounded bg-neutral-700 px-3 py-1 text-sm disabled:opacity-50">Open subfolder</button>
        <div className="mt-3 rounded border border-blue-800 bg-neutral-950 p-3 text-sm">
          <span className="block text-neutral-400">Folder that will be opened:</span>
          <strong className="block break-all">{folder?.path ?? "Choose a folder"}</strong>
        </div>
        {folder && <details className="mt-2 text-xs text-neutral-400">
          <summary>Archive storage</summary>
          <p className="mt-1">Existing archives inside this folder are reused. Existing databases at this folder or above it:</p>
          {folder.stores.length === 0 ? <p>None found. A new archive is created here only if no saved archive can be reused.</p> : <ul>{folder.stores.map((store) => <li key={store.root} className="mt-1 break-all">{store.root} — {store.state === "databaseFound" ? "database found" : "incomplete or unavailable"}</li>)}</ul>}
          <p className="mt-1">Each archive keeps its database in .tripviewer and its generated videos in Timelapses. The folder above remains the viewing scope.</p>
        </details>}
        {busy && <p role="status" className="mt-2 text-sm">Reading folder…</p>}
        {error && <p role="alert" className="mt-2 break-all text-sm text-red-400">{error}</p>}
        <div className="mt-4 flex justify-end gap-2">
          <button autoFocus onClick={onClose} className="rounded bg-neutral-700 px-4 py-2 text-sm">Cancel</button>
          <button disabled={busy || !folder || !!error || path !== folder.path} onClick={() => onChoose(folder!.path)} className="rounded bg-blue-600 px-4 py-2 text-sm disabled:opacity-50">Open this folder</button>
        </div>
      </section>
    </div>
  );
}
