import { invoke } from "@tauri-apps/api/core";

export interface CurrentArchive {
  root: string;
  label: string;
}

export interface RecentArchive {
  path: string;
  label: string;
  lastOpenedMs: number;
  online: boolean;
}

export interface ArchiveLocation {
  /** Runtime locator; do not persist machine-specific collection paths. */
  root: string;
  state: "databaseFound" | "missingDatabase" | "unavailable";
}

export interface ArchiveDiscovery {
  scope: string;
  ancestors: ArchiveLocation[];
  owners: ArchiveLocation[];
}

/** Read-only boundary inventory; does not open or validate database schemas. */
export function discoverArchives(path: string): Promise<ArchiveDiscovery> {
  return invoke<ArchiveDiscovery>("discover_archives", { path });
}

/**
 * Open the archive at `path`, replacing any currently-open archive.
 * Persists `last_archive` and bumps the recent list. Returns the
 * resolved info (canonicalized path + display label).
 */
export function openArchive(path: string): Promise<CurrentArchive> {
  return invoke<CurrentArchive>("open_archive", { path });
}

export function closeArchive(): Promise<void> {
  return invoke<void>("close_archive");
}

export function currentArchive(): Promise<CurrentArchive | null> {
  return invoke<CurrentArchive | null>("current_archive");
}

export function listRecentArchives(): Promise<RecentArchive[]> {
  return invoke<RecentArchive[]>("list_recent_archives");
}

export function forgetArchive(path: string): Promise<void> {
  return invoke<void>("forget_archive", { path });
}

export interface TripReference {
  ownerRoot: string;
  tripId: string;
}

export interface SavedTripVersion extends TripReference {
  segmentCount: number;
  timelapseCount: number;
  tagCount: number;
  requiresFullArchive: boolean;
  partial?: boolean;
}

export interface CatalogTrip extends TripReference {
  startTime: string;
  endTime: string;
  durationS: number;
  segmentCount: number;
  eventCount: number;
  sizeBytes: number | null;
  folder: string;
  archiveOnly: boolean;
  partial: boolean;
  requiresFullArchive: boolean;
  unresolvedPaths: boolean;
  otherVersions: SavedTripVersion[];
  manualMerge: boolean;
  timelapseCount: number;
  tagCount: number;
  containedTrips: CatalogTrip[];
  overlapConflict: boolean;
}

export interface CollectionCatalog {
  root: string;
  label: string;
  owners: { root: string; schemaVersion: number | null; error: string | null }[];
  trips: CatalogTrip[];
}

export function openArchiveCollection(path: string): Promise<CollectionCatalog> {
  return invoke("open_archive_collection", { path });
}

export function readArchiveCollection(path: string, restartGps = false): Promise<CollectionCatalog> {
  return invoke("read_archive_collection", restartGps ? { path, restartGps } : { path });
}

export function openStoredArchive(reference: TripReference, scope: string): Promise<{
  archive: CurrentArchive;
  result: import("../types/model").ScanResult;
}> {
  return invoke("open_stored_archive", {
    path: reference.ownerRoot,
    scope,
    tripId: reference.tripId,
  });
}

export interface ReconcileReport {
  addedTrips: number;
  addedSegments: number;
  retainedSegments: number;
  issues: string[];
}

export function reconcileArchiveCollection(path: string): Promise<ReconcileReport> {
  return invoke("reconcile_archive_collection", { path });
}

export interface ArchiveFolderListing {
  path: string;
  parent: string | null;
  directories: { name: string; path: string }[];
  stores: ArchiveLocation[];
}

/** Read-only navigation, with no database creation or recursive media scan. */
export function browseArchiveFolder(path?: string): Promise<ArchiveFolderListing> {
  return invoke("browse_archive_folder", { path: path ?? null });
}
