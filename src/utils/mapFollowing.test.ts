import { describe, expect, it } from "vitest";
import { mapGestureActive, outsideFollowArea, updateMapGesture } from "./mapFollowing";

describe("map follow area", () => {
  const size = { x: 600, y: 200 };

  it("uses a separate inset on each axis and leaves the boundary inside", () => {
    expect(outsideFollowArea({ x: 64, y: 40 }, size)).toBe(false);
    expect(outsideFollowArea({ x: 536, y: 160 }, size)).toBe(false);
    expect(outsideFollowArea({ x: 63, y: 100 }, size)).toBe(true);
    expect(outsideFollowArea({ x: 300, y: 161 }, size)).toBe(true);
  });

  it("keeps an interior on narrow and resized maps", () => {
    expect(outsideFollowArea({ x: 6, y: 15 }, { x: 24, y: 60 })).toBe(false);
    expect(outsideFollowArea({ x: 6, y: 14 }, { x: 24, y: 60 })).toBe(true);
    expect(outsideFollowArea({ x: 310, y: 100 }, size)).toBe(false);
    expect(outsideFollowArea({ x: 310, y: 100 }, { x: 340, y: 200 })).toBe(true);
  });

  it("ignores unusable map sizes and points", () => {
    expect(outsideFollowArea({ x: -1, y: -1 }, { x: 0, y: 0 })).toBe(false);
    expect(outsideFollowArea({ x: Infinity, y: 50 }, size)).toBe(false);
  });
});

describe("map gestures", () => {
  const idle = { dragging: false, moving: false, zooming: false };

  it("waits for zoom and the inertial tail of a drag", () => {
    let gesture = updateMapGesture(idle, "dragstart", false);
    gesture = updateMapGesture(gesture, "zoomstart", false);
    gesture = updateMapGesture(gesture, "zoomend", false);
    expect(mapGestureActive(gesture)).toBe(true);
    gesture = updateMapGesture(gesture, "dragend", false);
    expect(mapGestureActive(gesture)).toBe(true);
    expect(mapGestureActive(updateMapGesture(gesture, "moveend", false))).toBe(false);
  });

  it("keeps a zoom active after the drag ends and ignores app movements", () => {
    let gesture = updateMapGesture(idle, "dragstart", false);
    gesture = updateMapGesture(gesture, "zoomstart", false);
    gesture = updateMapGesture(gesture, "dragend", false);
    gesture = updateMapGesture(gesture, "moveend", false);
    expect(mapGestureActive(gesture)).toBe(true);
    expect(updateMapGesture(gesture, "zoomend", true)).toBe(gesture);
    expect(mapGestureActive(updateMapGesture(gesture, "zoomend", false))).toBe(false);
    expect(updateMapGesture(idle, "movestart", true)).toBe(idle);
  });
});
