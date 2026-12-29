import { useMemo } from "react";
import { CircleMarker, Polyline, useMapEvents } from "react-leaflet";
import type { CameraKind, GpsPoint } from "../../types/model";
import { routeRunsForCamera } from "./routeContinuity";
import { routeSeekTime } from "./routeSeek";
import { useStore } from "../../state/store";
import { computeTripTime } from "../../utils/tripTime";

interface Props {
  points: GpsPoint[];
  cameraKind: CameraKind;
  onSeekTripTime: (time: number) => void;
}

export function TrackPolyline({ points, cameraKind, onSeekTripTime }: Props) {
  const runs = useMemo(
    () => routeRunsForCamera(points, cameraKind),
    [points, cameraKind],
  );

  const map = useMapEvents({
    click(event) {
      const { trips, loadedTripId, activeSegmentId, currentTime, sourceMode, activeSpeedCurve } =
        useStore.getState();
      const trip = trips.find((trip) => trip.id === loadedTripId);
      const tripTime = computeTripTime(trip, activeSegmentId, currentTime, sourceMode, activeSpeedCurve);
      const target = routeSeekTime(
        runs,
        event.layerPoint,
        (point) => map.latLngToLayerPoint([point.lat, point.lon]),
        tripTime,
      );
      if (target !== null) onSeekTripTime(target);
    },
  });

  if (runs.length === 0) return null;

  return (
    <>
      {runs.map((run, index) => run.length === 1 ? (
        <CircleMarker
          key={index}
          center={[run[0].lat, run[0].lon]}
          radius={4}
          pathOptions={{ color: "#3b82f6", className: "tripviewer-route" }}
        />
      ) : (
        <Polyline
          key={index}
          positions={run.map((p) => [p.lat, p.lon] as [number, number])}
          pathOptions={{ className: "tripviewer-route", color: "#3b82f6", weight: 5, opacity: 0.7 }}
        />
      ))}
    </>
  );
}
