import { useEffect, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { getTimelapseSettings, setTimelapseCacheDirectory } from "../../ipc/timelapse";

/** Machine-local work space, shared by every tier of the active trip. */
export function SourceCacheConfig() {
  const [path, setPath] = useState<string | null>(null);
  const [busy, setBusy] = useState(true);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    let active = true;
    void getTimelapseSettings().then((settings) => {
      if (active) setPath(settings.cacheDir ?? null);
    }).catch((error) => {
      if (active) setError(String(error));
    }).finally(() => { if (active) setBusy(false); });
    return () => { active = false; };
  }, []);

  async function save(next: string | null) {
    setBusy(true);
    setError(null);
    try {
      await setTimelapseCacheDirectory(next);
      setPath(next);
    } catch (error) {
      setError(error instanceof Error ? error.message : String(error));
    } finally {
      setBusy(false);
    }
  }

  return (
    <section className="mt-5 border-t border-neutral-700 pt-4" aria-label="Local working cache">
      <h3 className="text-sm font-medium text-neutral-200">Local working cache</h3>
      <p className="mt-2 text-xs text-neutral-400">
        Prepare each camera source once for 8×, 16× and 60×. If your archive is on
        a USB drive, choose a cache folder on your computer’s internal storage.
        Keeping temporary files on a separate physical drive can reduce competing
        reads and writes and improve performance. Finished timelapses remain in
        the archive.
      </p>
      <p className="mt-2 break-all text-xs text-neutral-300">{path ?? "Application cache folder (default)"}</p>
      <div className="mt-2 flex gap-2">
        <button disabled={busy} className="rounded bg-neutral-700 px-3 py-1 text-xs disabled:opacity-50"
          onClick={() => void (async () => {
            try {
              const selected = await open({ directory: true, multiple: false, title: "Choose local working cache", ...(path ? { defaultPath: path } : {}) });
              if (typeof selected === "string") await save(selected);
            } catch (error) { setError(String(error)); }
          })()}>Choose folder…</button>
        <button disabled={busy || path === null} className="rounded bg-neutral-700 px-3 py-1 text-xs disabled:opacity-50"
          onClick={() => void save(null)}>Use system default</button>
      </div>
      <p className="mt-2 text-xs text-neutral-500">
        Applies to new runs. Each temporary source can be as large as its original
        camera files and is removed after that channel’s selected timelapses finish.
        If the next source cannot fit alongside the current one, it is prepared
        later. Available RAM is used through the operating system file cache,
        without a second full-video buffer.
      </p>
      {error && <p role="alert" className="mt-2 text-xs text-red-400">{error}</p>}
    </section>
  );
}
