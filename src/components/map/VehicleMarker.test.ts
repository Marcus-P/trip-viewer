import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { GpsPoint } from "../../types/model";

const fixture = vi.hoisted(() => {
  const effects = new Map<number, { deps: unknown[]; cleanup?: () => void }>();
  const slots = new Map<number, unknown>();
  const pending: (() => void)[] = [];
  let index = 0;
  let changed = false;

  function same(a: unknown[], b: unknown[]) {
    return a.length === b.length && a.every((value, i) => Object.is(value, b[i]));
  }

  return {
    effects, slots, pending,
    handlers: {} as Record<string, () => void>,
    state: {
      loadedTripId: "trip",
      isPlaying: true,
      mapFollowing: { margin: "medium", resume: "never" },
    },
    map: {
      getSize: () => ({ x: 600, y: 400 }),
      invalidateSize: vi.fn(),
      fitBounds: vi.fn(),
      setView: vi.fn(),
      latLngToContainerPoint: () => ({ x: 1, y: 200 }),
      panTo: vi.fn(),
    },
    render(component: () => unknown) {
      let result: unknown;
      for (let count = 0; count < 10; count++) {
        index = 0;
        changed = false;
        result = component();
        pending.splice(0).forEach((effect) => effect());
        if (!changed) return result;
      }
      throw new Error("VehicleMarker did not settle");
    },
    react: {
      useRef(initial: unknown) {
        const key = index++;
        if (!slots.has(key)) slots.set(key, { current: initial });
        return slots.get(key);
      },
      useState(initial: unknown) {
        const key = index++;
        if (!slots.has(key)) slots.set(key, typeof initial === "function" ? initial() : initial);
        return [slots.get(key), (next: unknown) => {
          const value = typeof next === "function" ? next(slots.get(key)) : next;
          if (!Object.is(slots.get(key), value)) {
            slots.set(key, value);
            changed = true;
          }
        }];
      },
      useMemo<T>(create: () => T, deps: unknown[]) {
        const key = index++;
        const previous = slots.get(key) as { deps: unknown[]; value: T } | undefined;
        if (previous && same(previous.deps, deps)) return previous.value;
        const value = create();
        slots.set(key, { deps, value });
        return value;
      },
      useEffect(effect: () => (() => void) | void, deps: unknown[]) {
        const key = index++;
        const previous = effects.get(key);
        if (previous && same(previous.deps, deps)) return;
        pending.push(() => {
          previous?.cleanup?.();
          effects.set(key, { deps, cleanup: effect() || undefined });
        });
      },
    },
  };
});

vi.mock("react", () => ({
  ...fixture.react,
  useCallback: <T,>(callback: T, deps: unknown[]) => fixture.react.useMemo(() => callback, deps),
}));
vi.mock("leaflet", () => ({ DomEvent: { disableClickPropagation: vi.fn() } }));
vi.mock("react-leaflet", () => ({
  CircleMarker: () => null,
  useMap: () => fixture.map,
  useMapEvents: (handlers: Record<string, () => void>) => Object.assign(fixture.handlers, handlers),
}));
vi.mock("../../state/store", () => ({
  useStore: Object.assign((select: (state: typeof fixture.state) => unknown) => select(fixture.state), {
    getState: () => fixture.state,
  }),
}));
vi.mock("../../engine/interpolate", () => ({
  interpolateGps: (_: unknown, time: number) =>
    time < 0 ? null : { lat: time, lon: 12, stale: time === 0 },
}));

import { VehicleMarker } from "./VehicleMarker";

const points = [{ lat: 10, lon: 12 }] as GpsPoint[];
type Element = {
  type: unknown;
  props: { children?: Element | Element[]; onClick?: () => void };
};

function render(time: number) {
  function findButton(element: Element | Element[] | undefined): (() => void) | undefined {
    if (!element) return;
    if (Array.isArray(element)) {
      for (const child of element) {
        const click = findButton(child);
        if (click) return click;
      }
    } else {
      if (element.type === "button") return element.props.onClick;
      return findButton(element.props?.children);
    }
  }

  const tree = fixture.render(() => VehicleMarker({
    gpsPoints: points,
    tripGpsPoints: points,
    interpolationTime: time,
    reading: false,
  }));
  return findButton(tree as Element);
}

beforeEach(() => {
  vi.useFakeTimers();
  fixture.state.loadedTripId = "trip";
  fixture.state.isPlaying = true;
  fixture.state.mapFollowing = { margin: "medium", resume: "never" };
  vi.clearAllMocks();
});

afterEach(() => {
  for (const effect of fixture.effects.values()) effect.cleanup?.();
  fixture.effects.clear();
  fixture.slots.clear();
  vi.useRealTimers();
});

describe("VehicleMarker following", () => {
  it.each([
    ["dragstart", "dragend", "moveend"],
    ["zoomstart", "zoomend"],
  ])("holds the viewport after %s until recentered, without changing zoom", (...events) => {
    render(1);
    fixture.map.panTo.mockClear();
    fixture.map.setView.mockClear();
    events.forEach((event) => fixture.handlers[event]());
    const recenter = render(2);
    vi.advanceTimersByTime(60_000);
    expect(render(3)).toBeTypeOf("function");
    expect(fixture.map.panTo).not.toHaveBeenCalled();
    recenter?.();
    expect(render(4)).toBeUndefined();
    expect(fixture.map.panTo).toHaveBeenLastCalledWith([4, 12], { animate: false });
    expect(fixture.map.setView).not.toHaveBeenCalled();
  });

  it("waits for overlapping gestures, restarts the delay, and skips stale fixes", () => {
    fixture.state.mapFollowing.resume = "after10";
    render(1);
    fixture.handlers.dragstart();
    fixture.handlers.zoomstart();
    fixture.handlers.zoomend();
    render(2);
    vi.advanceTimersByTime(10_000);
    expect(render(3)).toBeTypeOf("function");
    fixture.handlers.dragend();
    fixture.handlers.moveend();
    render(3);
    vi.advanceTimersByTime(9_000);
    fixture.handlers.zoomstart();
    fixture.handlers.zoomend();
    render(3);
    fixture.map.panTo.mockClear();
    vi.advanceTimersByTime(9_999);
    expect(render(0)).toBeTypeOf("function");
    vi.advanceTimersByTime(1);
    expect(render(0)).toBeUndefined();
    expect(render(-1)).toBeUndefined();
    expect(fixture.map.panTo).not.toHaveBeenCalled();
    render(8);
    expect(fixture.map.panTo).toHaveBeenLastCalledWith([8, 12], { animate: false });
  });

  it("cleans up the resume timer when changing trips", () => {
    fixture.state.mapFollowing.resume = "after20";
    render(1);
    fixture.handlers.zoomstart();
    fixture.handlers.zoomend();
    expect(render(2)).toBeTypeOf("function");
    expect(vi.getTimerCount()).toBe(1);
    fixture.state.loadedTripId = "another";
    expect(render(3)).toBeUndefined();
    expect(vi.getTimerCount()).toBe(0);
  });

  it("does not mistake the initial fit or zoom for a manual movement", () => {
    fixture.map.fitBounds.mockImplementation(() => {
      fixture.handlers.zoomstart();
      fixture.handlers.zoomend();
    });
    try {
      expect(render(1)).toBeUndefined();
      expect(fixture.map.setView).toHaveBeenCalledWith([1, 12], 15, { animate: false });
    } finally {
      fixture.map.fitBounds.mockReset();
    }
  });
});
