interface Point {
  x: number;
  y: number;
}

export function outsideFollowArea(point: Point, size: Point): boolean {
  if (size.x <= 0 || size.y <= 0 || ![point.x, point.y, size.x, size.y].every(Number.isFinite)) {
    return false;
  }
  const inset = (length: number) => Math.min(length / 4, 64, Math.max(24, length * 0.2));
  const x = inset(size.x);
  const y = inset(size.y);
  return point.x < x || point.x > size.x - x || point.y < y || point.y > size.y - y;
}

export interface MapGesture {
  dragging: boolean;
  moving: boolean;
  zooming: boolean;
}

export type MapGestureEvent =
  | "dragstart" | "dragend" | "movestart" | "moveend" | "zoomstart" | "zoomend";

export function updateMapGesture(
  gesture: MapGesture,
  event: MapGestureEvent,
  automatic: boolean,
): MapGesture {
  if (automatic) return gesture;
  switch (event) {
    case "dragstart": return { ...gesture, dragging: true, moving: true };
    case "dragend": return { ...gesture, dragging: false };
    case "movestart": return gesture.zooming ? gesture : { ...gesture, moving: true };
    case "moveend": return gesture.dragging ? gesture : { ...gesture, moving: false };
    case "zoomstart": return { ...gesture, zooming: true };
    case "zoomend": return { ...gesture, zooming: false };
  }
}

export function mapGestureActive(gesture: MapGesture): boolean {
  return gesture.dragging || gesture.moving || gesture.zooming;
}
