import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { startTimelapse } from "../ipc/timelapse";
import { useStore } from "./store";

vi.mock("../ipc/timelapse", async (original) => ({
  ...await original<typeof import("../ipc/timelapse")>(),
  startTimelapse: vi.fn().mockResolvedValue({ gpuFellBack: false }),
}));

beforeEach(() => {
  useStore.setState({
    timelapseRunning: true,
    timelapseScanning: false,
    timelapseStartMs: 1_000,
    timelapseDurationMs: null,
    timelapseLastResult: null,
  });
});

afterEach(() => vi.restoreAllMocks());

for (const cancelled of [false, true]) {
  it(`freezes actual duration at completion (cancelled=${cancelled})`, () => {
    const clock = vi.spyOn(Date, "now").mockReturnValue(74_000);
    const result = { total: 3, done: 2, failed: 1, cancelled };
    useStore.getState().finishTimelapseRun(result);
    expect(useStore.getState().timelapseDurationMs).toBe(73_000);
    expect(useStore.getState().timelapseRunning).toBe(false);
    expect(useStore.getState().timelapseLastResult).toEqual(result);
    clock.mockReturnValue(200_000);
    useStore.getState().setMainView("player");
    useStore.getState().setMainView("timelapse");
    expect(useStore.getState().timelapseDurationMs).toBe(73_000);
  });
}

it("does not invent a duration when the start event was unavailable", () => {
  useStore.setState({ timelapseStartMs: null });
  useStore.getState().finishTimelapseRun({ total: 0, done: 0, failed: 0, cancelled: true });
  expect(useStore.getState().timelapseDurationMs).toBeNull();
});

it("clears the previous result and timing when the next run starts", async () => {
  useStore.setState({
    timelapseDurationMs: 73_000,
    timelapseLastResult: { total: 2, done: 2, failed: 0, cancelled: false },
  });
  await useStore.getState().startTimelapseRun({
    tripIds: ["synthetic"], tiers: ["8x"], channels: ["F"], scope: "newOnly",
  });
  expect(startTimelapse).toHaveBeenCalledOnce();
  expect(useStore.getState().timelapseDurationMs).toBeNull();
  expect(useStore.getState().timelapseLastResult).toBeNull();
  expect(useStore.getState().timelapseStartMs).toBeNull();
});
