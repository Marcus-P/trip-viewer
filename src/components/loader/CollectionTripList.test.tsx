import { beforeEach, expect, it, vi } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import { CollectionTripList } from "./CollectionTripList";
import { useStore } from "../../state/store";

// SSR normally reads Zustand's creation snapshot. Render the current event
// state here, as the mounted sidebar does after choosing a directory.
vi.mock("../../state/store", async (original) => {
  const actual = await original<typeof import("../../state/store")>();
  return {
    ...actual,
    useStore: Object.assign(
      <T,>(selector: (state: ReturnType<typeof actual.useStore.getState>) => T) => selector(actual.useStore.getState()),
      actual.useStore,
    ),
  };
});

vi.mock("../../state/archiveNavigation", () => ({
  refreshCollection: vi.fn(),
  selectCollection: vi.fn(),
  selectCollectionTrip: vi.fn(),
  updateCollection: vi.fn(),
}));
vi.mock("../../state/gpsPreparation", () => ({ prepareTripGps: vi.fn() }));

beforeEach(() => {
  useStore.setState(useStore.getInitialState(), true);
  useStore.setState({ status: "ready", collection: {
    root: "/library", label: "Library", owners: [], trips: [],
  } });
});
const render = () => renderToStaticMarkup(<CollectionTripList renderTrip={() => null} />);

it("keeps the normal empty view compact with one refresh action and no scan panel", () => {
  useStore.setState({ collectionScan: {
    root: "/library", phase: "ready", error: null,
    report: { addedTrips: 0, addedSegments: 0, retainedSegments: 39, issues: [] },
  } });
  const html = render();
  expect(html).toContain('aria-label="Refresh recordings"');
  expect(html).not.toContain("Scan new recordings");
  expect(html).not.toContain("saved segments retained");
  expect(html).not.toContain("Checking recordings and reading metadata");
  expect(html).toContain("Use Refresh to check again");
});

it("shows ongoing discovery instead of declaring the selected folder empty", () => {
  useStore.setState({ collectionScan: {
    root: "/library", phase: "scanning", report: null, error: null,
  } });
  const html = render();
  expect(html).toContain("Scanning…");
  expect(html).toContain("Looking for recordings");
  expect(html).not.toContain("No saved trips found");
  expect(html).toContain('aria-busy="true"');
});

it("ignores another folder's busy state and keeps retry available after an error", () => {
  useStore.setState({ collectionScan: {
    root: "/other", phase: "scanning", report: null, error: null,
  } });
  expect(render()).not.toContain("Scanning…");
  useStore.setState({ collectionScan: {
    root: "/library", phase: "error", report: null, error: "Disk unavailable",
  } });
  const html = render();
  expect(html).toContain('role="alert"');
  expect(html).toContain("Disk unavailable");
  expect(html).not.toContain('disabled=""');
});
