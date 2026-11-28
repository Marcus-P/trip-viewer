import { expect, it } from "vitest";
import { segmentGps } from "./segmentGps";
import { interpolateGps } from "../engine/interpolate";
import type { GpsPoint } from "../types/model";

const p = (time: number, speed: number): GpsPoint => ({ tOffsetS: time, speedMps: speed,
  lat: 0, lon: 0, altitudeM: 0, headingDeg: 0, fixOk: true });

it("does not interpolate a parking file anchor toward the next driving segment", () => {
  const track = [p(0, 0), p(1, 20), p(2, 20)];
  const clips = [{ durationS: 1 }, { durationS: 1 }];
  const parking = segmentGps(track, clips, 0);
  expect(parking).toEqual([track[0]]);
  expect(interpolateGps(parking, 0.5)?.speedMps).toBe(0);
  expect(segmentGps(track, clips, 1).map(point => point.tOffsetS)).toEqual([0, 1]);
});

it("keeps the final endpoint and never invents a point for a gap", () => {
  expect(segmentGps([p(2, 1)], [{ durationS: 1 }, { durationS: 1 }], 1)[0].tOffsetS).toBe(1);
  expect(segmentGps([p(2, 1)], [{ durationS: 1 }, { durationS: 1 }], 0)).toEqual([]);
  expect(segmentGps([], [{ durationS: NaN }], 0)).toEqual([]);
});
