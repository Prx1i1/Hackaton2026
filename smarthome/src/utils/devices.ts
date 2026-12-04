import type { Device, Room } from "../types";

export function roomIcon(room: Room) {
  if (room.icon) return room.icon;

  const name = room.name.toLowerCase();
  if (name.includes("living")) return "🛋️";
  if (name.includes("bed")) return "🛏️";
  if (name.includes("kitchen")) return "🍳";
  if (name.includes("bath")) return "🚿";
  if (name.includes("office")) return "💻";
  return "⌂";
}

export function deviceIcon(type: string) {
  const normalizedType = type.toLowerCase();
  if (normalizedType.includes("light") || normalizedType.includes("lamp")) return "◉";
  if (normalizedType.includes("thermostat") || normalizedType.includes("climate")) return "◌";
  if (normalizedType.includes("humid")) return "≈";
  if (normalizedType.includes("blind") || normalizedType.includes("curtain")) return "▤";
  if (normalizedType.includes("speaker") || normalizedType.includes("audio")) return "♫";
  if (normalizedType.includes("lock")) return "▣";
  return "◇";
}

export function isActive(status: Device["status"]) {
  return (
    status === true ||
    (typeof status === "string" &&
      ["on", "active", "true"].includes(status.toLowerCase()))
  );
}

export function statusLabel(status: Device["status"]) {
  if (typeof status === "boolean") return status ? "On" : "Off";
  return status;
}
