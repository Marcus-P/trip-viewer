import { describe, expect, it } from "vitest";
import type { Trip } from "../../types/model";
import { buildTripFolders, folderTripOrder } from "./tripFolders";

function trip(id: string, files: string[]): Trip {
  return { id, segments: [{ channels: files.map((filePath) => ({ filePath })) }] } as Trip;
}

describe("folder presentation", () => {
  it("retains group hierarchy and uses the backend's compressed media locations", () => {
    const a = trip("a", ["front", "protected"]);
    const b = trip("b", ["other"]);
    const root = buildTripFolders([a, b], {
      front: "Camera-A/Group-1", protected: "Camera-A/Group-1", other: "Camera-A/Group-2",
    });
    expect(root.children[0].children.map((group) => group.label)).toEqual(["Group-1", "Group-2"]);
    expect(root.children[0].children[0].trips[0]).toBe(a);
    expect(folderTripOrder(root)).toEqual(["a", "b"]);
    expect(a.segments[0].channels).toHaveLength(2);
  });

  it("places a merged trip spanning groups once at their common ancestor", () => {
    const merged = trip("merged", ["first", "second"]);
    const root = buildTripFolders([merged], { first: "Camera/One", second: "Camera/Two" });
    expect(root.children[0].label).toBe("Camera");
    expect(root.children[0].trips).toEqual([merged]);
    expect(root.children[0].children).toEqual([]);
    expect(folderTripOrder(root)).toEqual(["merged"]);
  });

  it("retains archive-only and unresolved trips at the root rather than hiding them", () => {
    const archived = trip("archived", []);
    const unresolved = trip("unresolved", ["missing"]);
    const root = buildTripFolders([archived, unresolved], {});
    expect(root.trips).toEqual([archived, unresolved]);
  });

  it("does not interpret absolute or escaping paths as presentation hierarchy", () => {
    for (const path of ["../outside", "/absolute", "C:/absolute"]) {
      expect(buildTripFolders([trip("a", ["file"])], { file: path }).children).toEqual([]);
    }
  });
});
