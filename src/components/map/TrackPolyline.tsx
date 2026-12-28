import { useMemo } from "react";
import { CircleMarker, Polyline, useMap } from "react-leaflet";
import type { LeafletMouseEvent } from "leaflet";
import type { CameraKind, GpsPoint } from "../../types/model";
import { routeRunsForCamera } from "./routeContinuity";
import { routeSeekTime } from "./routeSeek";

interface Props {
  points: GpsPoint[];
  cameraKind: CameraKind;
  currentTripTime: number;
  onSeekTripTime: (time: number) => void;
}

export function TrackPolyline({
  points,
  cameraKind,
  currentTripTime,
  onSeekTripTime,
}: Props) {
  const map = useMap();
  const runs = useMemo(() => routeRunsForCamera(points, cameraKind), [points, cameraKind]);
  const click = (event: LeafletMouseEvent) => {
    const time = routeSeekTime(
      points,
      map.latLngToLayerPoint(event.latlng),
      (point) => map.latLngToLayerPoint([point.lat, point.lon]),
      currentTripTime,
    );
    if (time !== null) onSeekTripTime(time);
  };

  return (
    <>
      {runs.map((run, index) =>
        run.length === 1 ? (
          <CircleMarker
            key={index}
            center={[run[0].lat, run[0].lon]}
            radius={4}
            pathOptions={{ color: "#3b82f6", className: "tripviewer-route" }}
            eventHandlers={{ click }}
            bubblingMouseEvents={false}
          />
        ) : (
          <Polyline
            key={index}
            positions={run.map((point) => [point.lat, point.lon] as [number, number])}
            pathOptions={{ className: "tripviewer-route", color: "#3b82f6", weight: 5, opacity: 0.7 }}
            eventHandlers={{ click }}
            bubblingMouseEvents={false}
          />
        ),
      )}
    </>
  );
}
