import { invoke } from "@tauri-apps/api/core";
import type { MapFollowing } from "../utils/mapFollowing";

export function getMapFollowing(): Promise<MapFollowing> {
  return invoke("get_map_following");
}

export function setMapFollowing(value: MapFollowing): Promise<void> {
  return invoke("set_map_following", { value });
}
