import { invoke } from "@tauri-apps/api/core";
import type { Device, NewDevice, Room } from "../types";

type HomeSnapshot = {
  rooms: Room[];
  devices: Device[];
};

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function isRoom(value: unknown): value is Room {
  return (
    isRecord(value) &&
    typeof value.id === "string" &&
    typeof value.name === "string" &&
    Array.isArray(value.deviceIds) &&
    value.deviceIds.every((id) => typeof id === "string") &&
    (value.icon === undefined || typeof value.icon === "string")
  );
}

function isDevice(value: unknown): value is Device {
  return (
    isRecord(value) &&
    typeof value.id === "string" &&
    typeof value.name === "string" &&
    typeof value.type === "string" &&
    typeof value.roomId === "string" &&
    (typeof value.status === "string" || typeof value.status === "boolean")
  );
}

function isHomeSnapshot(value: unknown): value is HomeSnapshot {
  return (
    isRecord(value) &&
    Array.isArray(value.rooms) &&
    value.rooms.every(isRoom) &&
    Array.isArray(value.devices) &&
    value.devices.every(isDevice)
  );
}

export async function fetchHome(signal: AbortSignal): Promise<HomeSnapshot> {
  if (signal.aborted) {
    throw new Error("Home request was cancelled.");
  }

  const result: unknown = await invoke("get_home_snapshot");
  if (signal.aborted) {
    throw new Error("Home request was cancelled.");
  }
  if (!isHomeSnapshot(result)) {
    throw new Error("The Tauri home command returned an unexpected response.");
  }

  return result;
}

export async function createDevice(input: NewDevice): Promise<Device> {
  const result: unknown = await invoke("add_device", { input });
  if (!isDevice(result)) {
    throw new Error("The Tauri add-device command returned an unexpected response.");
  }
  return result;
}
