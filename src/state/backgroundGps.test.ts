import { beforeEach, expect, it, vi } from "vitest";
import { configureBackgroundGps, prepareSavedTripGps } from "../ipc/gps";
import { BackgroundQueue } from "./backgroundGps";

vi.mock("../ipc/gps", () => ({
  configureBackgroundGps: vi.fn(),
  prepareSavedTripGps: vi.fn(),
}));
vi.mock("./archiveNavigation", () => ({ currentLibrarySession: () => 1 }));
vi.mock("./gpsPreparation", () => ({ prepareTripGps: vi.fn() }));

beforeEach(() => {
  vi.mocked(configureBackgroundGps).mockReset().mockResolvedValue();
  vi.mocked(prepareSavedTripGps).mockReset().mockResolvedValue({ trip: null, points: [], skipped: true });
});

it("waits for native background configuration before dispatching and never overlaps queued trips", async () => {
  let enabled!: () => void;
  let finished!: (value: { trip: null; points: []; skipped: boolean }) => void;
  vi.mocked(configureBackgroundGps).mockImplementationOnce(() => new Promise((resolve) => { enabled = resolve; }));
  vi.mocked(prepareSavedTripGps).mockImplementationOnce(() => new Promise((resolve) => { finished = resolve; }));
  const queue = new BackgroundQueue();
  queue.configure("/library", true, 1);
  queue.update([{ owner: "/library/one", trip: "one", key: "one" }, { owner: "/library/two", trip: "two", key: "two" }]);
  await vi.waitFor(() => expect(configureBackgroundGps).toHaveBeenCalledWith("/library", true));
  expect(prepareSavedTripGps).not.toHaveBeenCalled();
  enabled();
  await vi.waitFor(() => expect(prepareSavedTripGps).toHaveBeenCalledTimes(1));
  expect(prepareSavedTripGps).toHaveBeenLastCalledWith("one", { archiveRoot: "/library/one", scopeRoot: "/library" });
  finished({ trip: null, points: [], skipped: false });
  await vi.waitFor(() => expect(prepareSavedTripGps).toHaveBeenCalledTimes(2));
  expect(prepareSavedTripGps).toHaveBeenLastCalledWith("two", { archiveRoot: "/library/two", scopeRoot: "/library" });
});

it("serializes a delayed disable before re-enable and discards an earlier library queue", async () => {
  let disabled!: () => void;
  vi.mocked(configureBackgroundGps).mockImplementationOnce(() => new Promise((resolve) => { disabled = resolve; }));
  const queue = new BackgroundQueue();
  queue.configure("/old", false, 1);
  queue.configure("/new", true, 2);
  queue.update([{ owner: "/new/owner", trip: "new", key: "new" }]);
  await vi.waitFor(() => expect(configureBackgroundGps).toHaveBeenCalledTimes(1));
  expect(prepareSavedTripGps).not.toHaveBeenCalled();
  disabled();
  await vi.waitFor(() => expect(prepareSavedTripGps).toHaveBeenCalledTimes(1));
  expect(configureBackgroundGps).toHaveBeenNthCalledWith(2, "/new", true);
  expect(prepareSavedTripGps).toHaveBeenCalledWith("new", { archiveRoot: "/new/owner", scopeRoot: "/new" });
});
