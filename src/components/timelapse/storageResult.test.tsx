import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, expect, it, vi } from "vitest";
import { useStore } from "../../state/store";
import { TimelapseView } from "./TimelapseView";

// Server rendering normally reads Zustand's creation snapshot. Use the actual
// completed-run state here, as the mounted application does after its event.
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

afterEach(() => useStore.setState({ timelapseLastResult: null }));

it("retains and displays the reason when storage safety stops a run", () => {
  const message = "Encoding stopped: local working cache is below the safety reserve. Completed videos are retained.";
  useStore.setState({ timelapseRunning: true, trips: [], timelapseStartMs: null });
  useStore.getState().finishTimelapseRun({
    total: 9, done: 2, failed: 0, cancelled: true, errorMessage: message,
  });
  const html = renderToStaticMarkup(<TimelapseView />);
  expect(html).toContain("Timelapse run stopped");
  expect(html).toContain('role="alert"');
  expect(html).toContain(message);
  expect(useStore.getState().timelapseRunning).toBe(false);
});
