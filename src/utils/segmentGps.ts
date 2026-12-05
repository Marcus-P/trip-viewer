import type { GpsPoint } from "../types/model";

/** Segment intervals share the trip clock, but not the next segment's fix.
 * Keep the final trip endpoint; every earlier segment owns [start, end).
 */
export function segmentGps(
  points: readonly GpsPoint[],
  segments: readonly { durationS: number }[],
  index: number,
): GpsPoint[] {
  if (index < 0 || index >= segments.length) return [];
  let start = 0;
  for (let i = 0; i <= index; i++) {
    if (!Number.isFinite(segments[i].durationS) || segments[i].durationS < 0) return [];
    if (i < index) start += segments[i].durationS;
  }
  const end = start + segments[index].durationS;
  const last = index === segments.length - 1;
  return points.filter(point => point.tOffsetS >= start &&
    (point.tOffsetS < end || (last && point.tOffsetS === end)))
    .map(point => ({ ...point, tOffsetS: point.tOffsetS - start }));
}
