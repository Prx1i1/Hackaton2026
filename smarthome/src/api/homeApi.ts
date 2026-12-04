import type { Device, NewDevice, Room } from "../types";

const API_BASE_URL = (import.meta.env.VITE_API_BASE_URL ?? "").replace(/\/+$/, "");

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

export function isDevice(value: unknown): value is Device {
  return (
    isRecord(value) &&
    typeof value.id === "string" &&
    typeof value.name === "string" &&
    typeof value.type === "string" &&
    typeof value.roomId === "string" &&
    (typeof value.status === "string" || typeof value.status === "boolean")
  );
}

function isArrayOf<T>(
  value: unknown,
  isItem: (item: unknown) => item is T,
): value is T[] {
  return Array.isArray(value) && value.every(isItem);
}

async function getJson(path: string, signal?: AbortSignal): Promise<unknown> {
  const response = await fetch(`${API_BASE_URL}${path}`, { signal });
  if (!response.ok) {
    throw new Error(`Request failed for ${path} (${response.status}).`);
  }
  return response.json();
}

export async function fetchHome(signal: AbortSignal) {
  const [roomsData, devicesData] = await Promise.all([
    getJson("/api/rooms", signal),
    getJson("/api/devices", signal),
  ]);

  if (!isArrayOf(roomsData, isRoom)) {
    throw new Error("The response from /api/rooms has an unexpected format.");
  }
  if (!isArrayOf(devicesData, isDevice)) {
    throw new Error("The response from /api/devices has an unexpected format.");
  }

  return { rooms: roomsData, devices: devicesData };
}

export async function createDevice(input: NewDevice): Promise<Device> {
  const response = await fetch(`${API_BASE_URL}/api/devices`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(input),
  });
  if (!response.ok) {
    throw new Error(`Could not add device (${response.status}).`);
  }

  const result: unknown = await response.json();
  if (!isDevice(result)) {
    throw new Error("The response from adding a device has an unexpected format.");
  }
  return result;
}
