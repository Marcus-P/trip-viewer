import type { Trip } from "../../types/model";

export interface TripFolder {
  path: string;
  label: string;
  trips: Trip[];
  children: TripFolder[];
}

/** Project existing trips without changing their identity or segment membership.
 * A trip spanning groups belongs at their common ancestor, never to a guessed
 * group or several independently editable copies. Missing source paths (including
 * archive-only trips) remain visible at the selected root. */
export function buildTripFolders(
  trips: Trip[],
  directories: Record<string, string>,
): TripFolder {
  const root: TripFolder = { path: "", label: "", trips: [], children: [] };
  for (const trip of trips) {
    const files = trip.segments.flatMap((segment) => segment.channels.map((channel) => channel.filePath));
    let common: string[] | null = null;
    for (const file of files) {
      const directory = directories[file];
      if (directory == null) {
        common = [];
        break;
      }
      const parts = directory.split("/").filter(Boolean);
      if (parts.some((part) => part === "." || part === "..") || directory.startsWith("/") || /^[A-Za-z]:/.test(directory)) {
        common = [];
        break;
      }
      if (common === null) {
        common = parts;
      } else {
        let length = 0;
        while (length < common.length && common[length] === parts[length]) {
          length += 1;
        }
        common = common.slice(0, length);
      }
    }
    let folder = root;
    for (const label of common ?? []) {
      const path = folder.path ? `${folder.path}/${label}` : label;
      let child = folder.children.find((candidate) => candidate.path === path);
      if (!child) {
        child = { path, label, trips: [], children: [] };
        folder.children.push(child);
      }
      folder = child;
    }
    folder.trips.push(trip);
  }
  function sort(folder: TripFolder) {
    folder.children.sort((a, b) => a.label.localeCompare(b.label));
    folder.children.forEach(sort);
  }
  sort(root);
  return root;
}

export function folderTripOrder(folder: TripFolder): string[] {
  return [...folder.trips.map((trip) => trip.id), ...folder.children.flatMap(folderTripOrder)];
}
