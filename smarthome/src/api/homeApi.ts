import { invoke } from "@tauri-apps/api/core";
import type {
  Device,
  DeviceSettings,
  DeviceSettingsUpdate,
  HomeSnapshot,
  NewDevice,
  Room,
  TemperatureSample,
} from "../types";

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function isTime(value: unknown): value is string {
  return typeof value === "string" && /^([01]\d|2[0-3]):[0-5]\d$/.test(value);
}

function getLocalTime(): string {
  const now = new Date();
  return `${String(now.getHours()).padStart(2, "0")}:${String(now.getMinutes()).padStart(2, "0")}`;
}

function isRoom(value: unknown): value is Room {
  return (
    isRecord(value) &&
    typeof value.id === "string" &&
    typeof value.name === "string" &&
    Array.isArray(value.deviceIds) &&
    value.deviceIds.every((id) => typeof id === "string") &&
    (value.icon === undefined ||
      value.icon === null ||
      typeof value.icon === "string")
  );
}

function isDevice(value: unknown): value is Device {
  return (
    isRecord(value) &&
    typeof value.id === "string" &&
    typeof value.name === "string" &&
    typeof value.type === "string" &&
    (typeof value.roomId === "string" || value.roomId === null) &&
    (typeof value.status === "string" || typeof value.status === "boolean") &&
    isDeviceSettings(value.settings)
  );
}

function isDeviceSettings(value: unknown): value is DeviceSettings {
  if (!isRecord(value)) return false;
  return (
    (value.power === undefined || typeof value.power === "boolean") &&
    (value.brightness === undefined ||
      (typeof value.brightness === "number" &&
        Number.isInteger(value.brightness) &&
        value.brightness >= 0 &&
        value.brightness <= 100)) &&
    (value.color === undefined ||
      (typeof value.color === "string" && /^#[\da-fA-F]{6}$/.test(value.color))) &&
    (value.targetTemperature === undefined ||
      (typeof value.targetTemperature === "number" &&
        value.targetTemperature >= 16 &&
        value.targetTemperature <= 30)) &&
    (value.targetHumidity === undefined ||
      (typeof value.targetHumidity === "number" &&
        Number.isInteger(value.targetHumidity) &&
        value.targetHumidity >= 30 &&
        value.targetHumidity <= 70)) &&
    (value.position === undefined ||
      (typeof value.position === "number" &&
        Number.isInteger(value.position) &&
        value.position >= 0 &&
        value.position <= 100)) &&
    (value.currentTemperature === undefined ||
      typeof value.currentTemperature === "number") &&
    (value.currentHumidity === undefined ||
      (typeof value.currentHumidity === "number" &&
        Number.isInteger(value.currentHumidity) &&
        value.currentHumidity >= 0 &&
        value.currentHumidity <= 100)) &&
    (value.currentCo2 === undefined ||
      (typeof value.currentCo2 === "number" &&
        Number.isInteger(value.currentCo2) &&
        value.currentCo2 >= 0 &&
        value.currentCo2 <= 10_000)) &&
    (value.smokeDetected === undefined ||
      typeof value.smokeDetected === "boolean") &&
    (value.waterLeakDetected === undefined ||
      typeof value.waterLeakDetected === "boolean") &&
    (value.batteryLevel === undefined ||
      (typeof value.batteryLevel === "number" &&
        Number.isInteger(value.batteryLevel) &&
        value.batteryLevel >= 0 &&
        value.batteryLevel <= 100))
  );
}

function isTemperatureSample(value: unknown): value is TemperatureSample {
  return (
    isRecord(value) &&
    typeof value.roomId === "string" &&
    typeof value.recordedAt === "number" &&
    Number.isInteger(value.recordedAt) &&
    typeof value.temperature === "number" &&
    Number.isFinite(value.temperature) &&
    typeof value.humidity === "number" &&
    Number.isInteger(value.humidity) &&
    value.humidity >= 0 &&
    value.humidity <= 100
  );
}

function isHomeSnapshot(value: unknown): value is HomeSnapshot {
  return (
    isRecord(value) &&
    Array.isArray(value.rooms) &&
    value.rooms.every(isRoom) &&
    Array.isArray(value.devices) &&
    value.devices.every(isDevice) &&
    typeof value.automationEnabled === "boolean" &&
    Array.isArray(value.heatingAiRoomIds) &&
    value.heatingAiRoomIds.every((id) => typeof id === "string") &&
    Array.isArray(value.lightingAiRoomIds) &&
    value.lightingAiRoomIds.every((id) => typeof id === "string") &&
    isTime(value.localTime) &&
    (value.timeOverride === null || isTime(value.timeOverride)) &&
    typeof value.outdoorTemperature === "number" &&
    Number.isFinite(value.outdoorTemperature)
  );
}

export async function fetchHome(signal: AbortSignal): Promise<HomeSnapshot> {
  if (signal.aborted) {
    throw new Error("Home request was cancelled.");
  }

  const result: unknown = await invoke("get_home_snapshot", {
    localTime: getLocalTime(),
  });
  if (signal.aborted) {
    throw new Error("Home request was cancelled.");
  }
  if (!isHomeSnapshot(result)) {
    throw new Error("The Tauri home command returned an unexpected response.");
  }

  return result;
}

export async function fetchTemperatureHistory(
  roomId: string,
): Promise<TemperatureSample[]> {
  const result: unknown = await invoke("get_temperature_history", { roomId });
  if (!Array.isArray(result) || !result.every(isTemperatureSample)) {
    throw new Error(
      "The Tauri temperature-history command returned an unexpected response.",
    );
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

export async function createRoom(name: string): Promise<Room> {
  const result: unknown = await invoke("add_room", { name });
  if (!isRoom(result)) {
    throw new Error("The Tauri add-room command returned an unexpected response.");
  }
  return result;
}

export async function renameRoom(roomId: string, name: string): Promise<Room> {
  const result: unknown = await invoke("rename_room", { roomId, name });
  if (!isRoom(result)) {
    throw new Error("The Tauri rename-room command returned an unexpected response.");
  }
  return result;
}

export async function removeRoom(roomId: string): Promise<HomeSnapshot> {
  const result: unknown = await invoke("delete_room", { roomId });
  if (!isHomeSnapshot(result)) {
    throw new Error("The Tauri delete-room command returned an unexpected response.");
  }
  return result;
}

export async function reorderRooms(roomIds: string[]): Promise<Room[]> {
  const result: unknown = await invoke("reorder_rooms", { roomIds });
  if (!Array.isArray(result) || !result.every(isRoom)) {
    throw new Error("The Tauri reorder-rooms command returned an unexpected response.");
  }
  return result;
}

export async function removeDevice(deviceId: string): Promise<HomeSnapshot> {
  const result: unknown = await invoke("delete_device", { deviceId });
  if (!isHomeSnapshot(result)) {
    throw new Error("The Tauri delete-device command returned an unexpected response.");
  }
  return result;
}

export async function setDeviceSettings(
  deviceId: string,
  updates: DeviceSettingsUpdate,
): Promise<Device> {
  const result: unknown = await invoke("set_device_settings", {
    deviceId,
    updates,
  });
  if (!isDevice(result)) {
    throw new Error("The Tauri device-settings command returned an unexpected response.");
  }
  return result;
}

export async function transferDeviceToRoom(
  deviceId: string,
  roomId: string | null,
): Promise<Device> {
  const result: unknown = await invoke("move_device", { deviceId, roomId });
  if (!isDevice(result)) {
    throw new Error("The Tauri move-device command returned an unexpected response.");
  }
  return result;
}

export async function setAiAutomation(enabled: boolean): Promise<HomeSnapshot> {
  const result: unknown = await invoke("set_ai_automation", { enabled });
  if (!isHomeSnapshot(result)) {
    throw new Error("The Tauri automation command returned an unexpected response.");
  }
  return result;
}

export async function setRoomAiAutomation(
  roomId: string,
  category: "heating" | "lighting",
  enabled: boolean,
): Promise<HomeSnapshot> {
  const result: unknown = await invoke("set_room_ai_automation", {
    roomId,
    category,
    enabled,
  });
  if (!isHomeSnapshot(result)) {
    throw new Error("The Tauri room AI-control command returned an unexpected response.");
  }
  return result;
}

export async function enableHeatingAiEverywhere(): Promise<HomeSnapshot> {
  const result: unknown = await invoke("enable_heating_ai_everywhere");
  if (!isHomeSnapshot(result)) {
    throw new Error("The Tauri heating-AI command returned an unexpected response.");
  }
  return result;
}

export async function enableAllAiEverywhere(): Promise<HomeSnapshot> {
  const result: unknown = await invoke("enable_all_ai_everywhere");
  if (!isHomeSnapshot(result)) {
    throw new Error("The Tauri all-AI command returned an unexpected response.");
  }
  return result;
}

export async function setTimeOverride(
  time: string | null,
): Promise<HomeSnapshot> {
  const result: unknown = await invoke("set_time_override", {
    time,
    localTime: getLocalTime(),
  });
  if (!isHomeSnapshot(result)) {
    throw new Error("The Tauri time-setting command returned an unexpected response.");
  }
  return result;
}
