import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { useStore } from "./store";

const initial = useStore.getState();
beforeEach(() => useStore.setState({
  trips: [],
  selectedTripIds: new Set(),
  tripSelectionAnchorId: null,
  undeleted: {},
}));
afterEach(() => useStore.setState({
  deleteClips: initial.deleteClips,
  trips: initial.trips,
  undeleted: initial.undeleted,
}));
it("adds a shift range in visible order while preserving an existing selection", () => {
  useStore.getState().toggleTripSelection("outside");
  useStore.getState().toggleTripSelection("c");
  useStore.getState().toggleTripSelection("a", { range: true, order: ["a", "b", "c"] });
  expect([...useStore.getState().selectedTripIds].sort()).toEqual(["a", "b", "c", "outside"]);
  expect(useStore.getState().tripSelectionAnchorId).toBe("a");
  useStore.getState().clearTripSelection();
  expect(useStore.getState().selectedTripIds.size).toBe(0);
  expect(useStore.getState().tripSelectionAnchorId).toBeNull();
});
it("toggles only the clicked row when the range anchor is filtered out", () => {
  useStore.getState().toggleTripSelection("hidden");
  useStore.getState().toggleTripSelection("b", { range: true, order: ["a", "b"] });
  expect([...useStore.getState().selectedTripIds].sort()).toEqual(["b", "hidden"]);
  useStore.getState().toggleTripSelection("b");
  expect([...useStore.getState().selectedTripIds]).toEqual(["hidden"]);
});
it("deletes originals sequentially and keeps failed trips selected", async () => {
  let finish!: () => void;
  const remove = vi.fn()
    .mockImplementationOnce(() => new Promise(resolve => {
      finish = () => resolve({ failures: [] });
    }))
    .mockResolvedValueOnce({ failures: [{ path: "b.mp4", message: "permission denied" }] })
    .mockRejectedValueOnce(new Error("offline"));
  const trips = ["a", "b", "c"].map(id => ({
    id, segments: [{ id }], startTime: "", endTime: "",
    cameraKind: "generic" as const, gpsSupported: false, archiveOnly: false,
  }));
  useStore.setState({
    trips: trips as typeof initial.trips,
    deleteClips: remove,
    selectedTripIds: new Set(["a", "b", "c"]),
    tripSelectionAnchorId: "a",
  });
  const result = useStore.getState().deleteOriginalsForTrips(["a", "b", "c"], true);
  expect(remove.mock.calls).toEqual([[["a"], true]]);
  finish();
  expect(await result).toEqual({
    failures: [
      { path: "b.mp4", message: "permission denied" },
      { path: "", message: "offline" },
    ],
  });
  expect(remove.mock.calls).toEqual([[["a"], true], [["b"], true], [["c"], true]]);
  expect([...useStore.getState().selectedTripIds]).toEqual(["b", "c"]);
});
