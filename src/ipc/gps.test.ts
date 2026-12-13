import { beforeEach, expect, it, vi } from "vitest";
import { Channel, invoke } from "@tauri-apps/api/core";
import { ensureTripGps, prepareSavedTripGps, resetGpsSession } from "./gps";
import type { Trip } from "../types/model";
vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn(), Channel: class { onmessage = () => {}; } }));
const trip = {
  id: "trip",
  segments: [
    { id: "archived", durationS: 60, isTombstone: true, gpsSupported: true, channels: [] },
    { id: "no-gps", durationS: 30, gpsSupported: false, channels: [{ label: "Front", filePath: "no-gps" }] },
    { id: "current", durationS: 180, gpsSupported: true, channels: [
      { label: "Front", filePath: "front" }, { label: "Rear", filePath: "rear" },
    ] },
  ],
} as unknown as Trip;
beforeEach(() => vi.mocked(invoke).mockReset());
it("keeps archived and GPS-less durations while excluding the failed camera", async () => {
  vi.mocked(invoke).mockResolvedValue([]);
  await ensureTripGps(trip, { current: ["Front"] }, true);
  expect(invoke).toHaveBeenCalledWith("ensure_trip_gps", expect.objectContaining({
    force: true,
    segments: [
      expect.objectContaining({ segmentId: "archived", durationS: 60, channels: [] }),
      expect.objectContaining({ segmentId: "no-gps", durationS: 30, channels: [] }),
      expect.objectContaining({ segmentId: "current", channels: [{ label: "Rear", path: "rear" }] }),
    ],
  }));
});
it("serializes concurrent failures and continues after a failed refresh", async () => {
  let reject!: (reason: Error) => void;
  vi.mocked(invoke).mockImplementationOnce(() => new Promise((_, fail) => { reject = fail; })).mockResolvedValueOnce([]);
  const first = ensureTripGps(trip, { current: ["Front"] }, true);
  const rejected = expect(first).rejects.toThrow("offline");
  const second = ensureTripGps(trip, { current: ["Front", "Rear"] }, true);
  await vi.waitFor(() => expect(invoke).toHaveBeenCalledTimes(1));
  reject(new Error("offline"));
  await rejected;
  await second;
  expect(invoke).toHaveBeenCalledTimes(2);
  expect(invoke).toHaveBeenLastCalledWith("ensure_trip_gps", expect.objectContaining({
    segments: expect.arrayContaining([expect.objectContaining({ segmentId: "current", channels: [] })]),
  }));
});

it("attaches a per-request progress channel when requested", async () => {
  const progress = vi.fn();
  vi.mocked(invoke).mockImplementationOnce(async (_command, args) => {
    const channel = (args as { onProgress: Channel<unknown> }).onProgress;
    channel.onmessage({ kind: "started", attempt: 1, total: 3 });
    return [];
  });
  await ensureTripGps(trip, {}, false, progress);
  expect(progress).toHaveBeenCalledWith({ kind: "started", attempt: 1, total: 3 });
});


it("binds equal trip IDs to independent owners instead of serializing unrelated archives", async () => {
  let finish!: (value: unknown) => void;
  vi.mocked(invoke).mockImplementation((command, args) => {
    if (command === "prioritize_trip_gps") return Promise.resolve();
    if ((args as { archiveRoot?: string } | undefined)?.archiveRoot === "/first") {
      return new Promise((resolve) => { finish = resolve; });
    }
    return Promise.resolve([]);
  });
  const first = ensureTripGps(trip, {}, false, undefined, { archiveRoot: "/first", scopeRoot: "/first" });
  const second = ensureTripGps(trip, {}, false, undefined, { archiveRoot: "/second", scopeRoot: "/second" });
  await second;
  expect(invoke).toHaveBeenCalledWith("ensure_trip_gps", expect.objectContaining({ archiveRoot: "/second", scopeRoot: "/second" }));
  finish([]);
  await first;
});

it("joins matching background work and replays segment progress without extracting twice", async () => {
  let finish!: (value: unknown) => void;
  let progressChannel!: Channel<unknown>;
  vi.mocked(invoke).mockImplementation((command, args) => {
    if (command === "prepare_saved_trip_gps") {
      progressChannel = (args as { onProgress: Channel<unknown> }).onProgress;
      return new Promise((resolve) => { finish = resolve; });
    }
    return Promise.resolve([]);
  });
  const context = { archiveRoot: "/shared", scopeRoot: "/shared" };
  const background = prepareSavedTripGps(trip.id, context);
  progressChannel.onmessage({ kind: "started", attempt: 1, total: 3 });
  progressChannel.onmessage({ kind: "segment", attempt: 1, completed: 1, total: 3, updates: [{ index: 0, points: [] }] });
  const progress = vi.fn();
  const selected = ensureTripGps(trip, {}, false, progress, context);
  await vi.waitFor(() => expect(progress).toHaveBeenCalledTimes(2));
  finish({ trip, points: [{ tOffsetS: 1 }], skipped: false });
  expect(await selected).toEqual([{ tOffsetS: 1 }]);
  await background;
  expect(invoke).toHaveBeenCalledWith("prioritize_trip_gps", { tripId: trip.id, ...context });
  expect(vi.mocked(invoke).mock.calls.filter(([command]) => command === "ensure_trip_gps")).toHaveLength(0);
});


it("does not join an old background response after reopening the same library", async () => {
  let finish!: (value: unknown) => void;
  vi.mocked(invoke).mockImplementation((command) => {
    if (command === "prepare_saved_trip_gps") return new Promise((resolve) => { finish = resolve; });
    return Promise.resolve([]);
  });
  const context = { archiveRoot: "/same", scopeRoot: "/same" };
  const old = prepareSavedTripGps(trip.id, context);
  resetGpsSession();
  expect(await ensureTripGps(trip, {}, false, undefined, context)).toEqual([]);
  expect(invoke).toHaveBeenCalledWith("ensure_trip_gps", expect.objectContaining(context));
  finish({ trip, points: [{ tOffsetS: 9 }], skipped: false });
  await old;
});
