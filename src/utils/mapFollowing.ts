interface Point {
  x: number;
  y: number;
}

export type MapFollowingMargin = "close" | "medium" | "far";
export type MapFollowingResume = "never" | "after10" | "after20" | "after30";

export interface MapFollowing {
  margin: MapFollowingMargin;
  resume: MapFollowingResume;
}

export const DEFAULT_MAP_FOLLOWING: MapFollowing = { margin: "medium", resume: "never" };

const MARGINS = {
  close: { fraction: 0.1, min: 12, max: 32 },
  medium: { fraction: 0.2, min: 24, max: 64 },
  far: { fraction: 0.3, min: 36, max: 96 },
};

export function outsideFollowArea(
  point: Point,
  size: Point,
  margin: MapFollowingMargin = "medium",
): boolean {
  if (size.x <= 0 || size.y <= 0 || ![point.x, point.y, size.x, size.y].every(Number.isFinite)) {
    return false;
  }
  const { fraction, min, max } = MARGINS[margin];
  const inset = (length: number) => Math.min(length / 4, max, Math.max(min, length * fraction));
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


const RESUME_DELAY = { never: 0, after10: 10_000, after20: 20_000, after30: 30_000 };

export function scheduleMapResume(
  setting: MapFollowingResume,
  resume: () => void,
): () => void {
  if (setting === "never") return () => {};
  const timer = setTimeout(resume, RESUME_DELAY[setting]);
  return () => clearTimeout(timer);
}
