import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { DomEvent } from "leaflet";
import { CircleMarker, useMap, useMapEvents } from "react-leaflet";
import { useStore } from "../../state/store";
import { interpolateGps } from "../../engine/interpolate";
import { mapGestureActive, outsideFollowArea, scheduleMapResume, updateMapGesture, type MapGestureEvent } from "../../utils/mapFollowing";
import type { GpsPoint } from "../../types/model";

/** Full size on a map 480 px wide or more. Smaller windows and higher display
 *  scaling make the map narrower, where the full-size dot hides the streets. */
function markerRadius(mapWidth: number): number {
  return Math.max(5, Math.min(8, mapWidth / 60));
}

interface Props {
  gpsPoints: GpsPoint[];
  /** Whole-trip GPS (all segments stitched), used to fit-bounds on
   *  trip select. Distinct from `gpsPoints`, which in Original mode
   *  is just the active segment's track and would fit-bounds to a
   *  small window around the start of the trip. */
  tripGpsPoints: GpsPoint[];
  /** Time to interpolate at. The caller decides whether this is
   *  segment-local seconds (matching `gpsPoints` from the active
   *  segment) in Original mode, or concat-time seconds (matching
   *  the trip-stitched `gpsPoints`) in tiered mode. */
  interpolationTime: number;
  /** More of the trip's GPS is still arriving. */
  reading: boolean;
  children?: React.ReactNode;
}

export function VehicleMarker({
  gpsPoints,
  tripGpsPoints,
  interpolationTime,
  reading,
  children,
}: Props) {
  const map = useMap();
  const [radius, setRadius] = useState(() => markerRadius(map.getSize().x));
  useMapEvents({ resize: () => setRadius(markerRadius(map.getSize().x)) });
  const loadedTripId = useStore((s) => s.loadedTripId);
  const isPlaying = useStore((s) => s.isPlaying);
  const { margin, resume } = useStore((s) => s.mapFollowing);
  const [suspendedTrip, setSuspendedTrip] = useState<string | null>(null);
  const [gestureEnd, setGestureEnd] = useState(0);
  const suspended = loadedTripId !== null && suspendedTrip === loadedTripId;
  const cancelResume = useRef<(() => void) | null>(null);
  const recenterPending = useRef(false);
  const protectControls = useCallback((element: HTMLDivElement | null) => {
    if (element) DomEvent.disableClickPropagation(element);
  }, []);
  const firstFitTripRef = useRef<string | null>(null);
  const fittedTripRef = useRef<string | null>(null);
  const zoomedInTripRef = useRef<string | null>(null);
  const gesture = useRef({ dragging: false, moving: false, zooming: false });
  const movingMap = useRef(false);
  const userZoomed = useRef(false);
  const userMovedMapRef = useRef(false);

  const interp = useMemo(
    () => interpolateGps(gpsPoints, interpolationTime),
    [gpsPoints, interpolationTime],
  );

  // Reset one-shots when the trip changes so the new trip gets its
  // own fit-bounds + first-play zoom-in.
  useEffect(() => {
    firstFitTripRef.current = null;
    fittedTripRef.current = null;
    zoomedInTripRef.current = null;
    userMovedMapRef.current = false;
    userZoomed.current = false;
    recenterPending.current = false;
    setSuspendedTrip(null);
  }, [loadedTripId]);

  // moveend also covers the inertial tail of a drag and keyboard pans.
  function onGesture(event: MapGestureEvent) {
    const wasActive = mapGestureActive(gesture.current);
    gesture.current = updateMapGesture(gesture.current, event, movingMap.current);
    if (movingMap.current) return;
    if (event === "zoomstart") userZoomed.current = true;
    if (mapGestureActive(gesture.current)) {
      userMovedMapRef.current = true;
      recenterPending.current = false;
      cancelResume.current?.();
      setSuspendedTrip(loadedTripId);
    } else if (wasActive) {
      setGestureEnd((end) => end + 1);
    }
  }

  useMapEvents({
    dragstart: () => onGesture("dragstart"),
    dragend: () => onGesture("dragend"),
    movestart: () => onGesture("movestart"),
    moveend: () => onGesture("moveend"),
    zoomstart: () => onGesture("zoomstart"),
    zoomend: () => onGesture("zoomend"),
  });

  // Fit-bounds as soon as any of the trip's GPS is available, and again when
  // all of it is, unless playback or the user has taken over the view.
  // maxZoom caps the initial view so very short trips don't end up
  // zoomed in tighter than the eventual vehicle-level zoom.
  useEffect(() => {
    if (!loadedTripId || fittedTripRef.current === loadedTripId) return;
    if (tripGpsPoints.length === 0 || mapGestureActive(gesture.current)) return;
    const takenOver =
      userMovedMapRef.current || zoomedInTripRef.current === loadedTripId;
    if (takenOver || (firstFitTripRef.current === loadedTripId && reading)) {
      if (!reading) fittedTripRef.current = loadedTripId;
      return;
    }

    firstFitTripRef.current = loadedTripId;
    if (!reading) fittedTripRef.current = loadedTripId;
    // Force a fresh size read before fitBounds. Leaflet's cached
    // _size can be stale on the first fit after mount, which makes
    // fitBounds compute the wrong center+zoom for the actual viewport.
    map.invalidateSize({ pan: false });
    const lats = tripGpsPoints.map((p) => p.lat);
    const lons = tripGpsPoints.map((p) => p.lon);
    movingMap.current = true;
    map.fitBounds(
      [
        [Math.min(...lats), Math.min(...lons)],
        [Math.max(...lats), Math.max(...lons)],
      ],
      // Animated, the map would still report its old bounds to pan-follow
      // below, which would then pan away from the route.
      { padding: [30, 30], maxZoom: 15, animate: false },
    );
    movingMap.current = false;
  }, [loadedTripId, tripGpsPoints, map, reading]);

  // First-play zoom-in: snap to the vehicle once per trip when
  // playback first starts and we have a usable interpolated point.
  // Subsequent plays don't re-zoom — the user owns zoom from here.
  // Intentionally per-trip, NOT per-segment: switching segments
  // within a trip lets pan-follow bring the new vehicle position
  // into view at whatever zoom the user has chosen, instead of
  // snapping back to 15× and overriding their context view.
  useEffect(() => {
    if (!loadedTripId || zoomedInTripRef.current === loadedTripId) return;
    if (!isPlaying || suspended || mapGestureActive(gesture.current) || userZoomed.current) return;
    if (!interp || interp.stale) return;

    zoomedInTripRef.current = loadedTripId;
    movingMap.current = true;
    map.setView([interp.lat, interp.lon], 15, { animate: false });
    movingMap.current = false;
  }, [loadedTripId, isPlaying, interp, map, suspended]);

  // Use container pixels so the margin follows the visible map at any zoom.
  // An immediate pan avoids overlapping animations at higher playback rates.
  const follow = useCallback((resizing: boolean) => {
    if (suspended || !interp || interp.stale || mapGestureActive(gesture.current) || movingMap.current) return;
    if (resizing && !useStore.getState().isPlaying && userMovedMapRef.current) return;
    const position: [number, number] = [interp.lat, interp.lon];
    const size = map.getSize();
    if (size.x <= 0 || size.y <= 0) return;
    if (recenterPending.current || outsideFollowArea(map.latLngToContainerPoint(position), size, margin)) {
      recenterPending.current = false;
      movingMap.current = true;
      map.panTo(position, { animate: false });
      movingMap.current = false;
    }
  }, [interp, map, margin, suspended]);

  useEffect(() => {
    follow(false);
  }, [follow]);

  useMapEvents({ resize: () => follow(true) });

  const recenter = useCallback(() => {
    if (mapGestureActive(gesture.current)) return;
    cancelResume.current?.();
    // Resume at the current zoom even if playback has not started yet.
    zoomedInTripRef.current = loadedTripId;
    recenterPending.current = true;
    setSuspendedTrip(null);
  }, [loadedTripId]);

  useEffect(() => {
    if (!suspended || mapGestureActive(gesture.current)) return;
    const cancel = scheduleMapResume(resume, recenter);
    cancelResume.current = cancel;
    return () => {
      cancel();
      cancelResume.current = null;
    };
  }, [gestureEnd, recenter, resume, suspended]);

  return (
    <>
      {interp && (
        <CircleMarker
          center={[interp.lat, interp.lon]}
          radius={radius}
          pathOptions={{
            color: interp.stale ? "#6b7280" : "#ef4444",
            fillColor: interp.stale ? "#6b7280" : "#ef4444",
            fillOpacity: interp.stale ? 0.4 : 0.9,
            weight: 2,
          }}
        />
      )}
      <div
        ref={protectControls}
        className="pointer-events-none absolute bottom-3 left-3 z-[1000] flex max-w-[60%] flex-col items-start gap-2"
      >
        {children}
        {suspended && (
          <button
            type="button"
            onClick={recenter}
            title="Recenter map and resume following"
            aria-label="Recenter map and resume following"
            className="pointer-events-auto rounded-md bg-neutral-900/90 p-2 text-neutral-200 shadow-lg hover:bg-neutral-800"
          >
            <svg aria-hidden="true" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
              <circle cx="12" cy="12" r="7" />
              <circle cx="12" cy="12" r="2" fill="currentColor" />
              <path d="M12 2v3m0 14v3M2 12h3m14 0h3" />
            </svg>
          </button>
        )}
      </div>
    </>
  );
}
