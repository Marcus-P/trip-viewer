import { afterEach, describe, expect, it, vi } from "vitest";
import { DEFAULT_MAP_FOLLOWING, mapGestureActive, outsideFollowArea, scheduleMapResume, updateMapGesture } from "./mapFollowing";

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

describe("configurable map following", () => {
  afterEach(() => vi.useRealTimers());

  it("uses medium and never by default and separates the three margins", () => {
    const size = { x: 600, y: 400 };
    expect(DEFAULT_MAP_FOLLOWING).toEqual({ margin: "medium", resume: "never" });
    expect(outsideFollowArea({ x: 50, y: 200 }, size, "close")).toBe(false);
    expect(outsideFollowArea({ x: 50, y: 200 }, size, "medium")).toBe(true);
    expect(outsideFollowArea({ x: 80, y: 200 }, size, "medium")).toBe(false);
    expect(outsideFollowArea({ x: 80, y: 200 }, size, "far")).toBe(true);
  });

  it.each([["after10", 10_000], ["after20", 20_000], ["after30", 30_000]] as const)(
    "resumes at the selected delay for %s",
    (setting, delay) => {
      vi.useFakeTimers();
      const resume = vi.fn();
      scheduleMapResume(setting, resume);
      vi.advanceTimersByTime(delay - 1);
      expect(resume).not.toHaveBeenCalled();
      vi.advanceTimersByTime(1);
      expect(resume).toHaveBeenCalledTimes(1);
    },
  );

  it("never resumes without a timer or retains a cancelled timer", () => {
    vi.useFakeTimers();
    const resume = vi.fn();
    scheduleMapResume("never", resume);
    const cancel = scheduleMapResume("after10", resume);
    vi.advanceTimersByTime(9_000);
    cancel();
    vi.advanceTimersByTime(60_000);
    expect(resume).not.toHaveBeenCalled();
    scheduleMapResume("after10", resume);
    vi.advanceTimersByTime(10_000);
    expect(resume).toHaveBeenCalledTimes(1);
  });
});
