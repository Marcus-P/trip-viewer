import type { ReactNode } from "react";
import type { Trip } from "../../types/model";
import { folderTripOrder, type TripFolder } from "./tripFolders";

export function TripFolderList({
  folder,
  renderTrip,
}: {
  folder: TripFolder;
  renderTrip: (trip: Trip) => ReactNode;
}) {
  return (
    <ul className="flex flex-col gap-1">
      {folder.trips.map(renderTrip)}
      {folder.children.map((child) => (
        <li key={child.path}>
          <details open>
            <summary className="cursor-pointer rounded px-2 py-2 text-sm text-neutral-300 hover:bg-neutral-800">
              <span className="mr-2" aria-hidden>📁</span>
              {child.label}
              <span className="ml-2 text-xs text-neutral-500">{folderTripOrder(child).length}</span>
            </summary>
            <div className="ml-3 border-l border-neutral-800 pl-1">
              <TripFolderList folder={child} renderTrip={renderTrip} />
            </div>
          </details>
        </li>
      ))}
    </ul>
  );
}
