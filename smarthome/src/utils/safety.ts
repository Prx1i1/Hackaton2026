import type { Device, Room } from "../types";

export type SafetyAlert = {
  id: string;
  severity: "warning" | "critical";
  title: string;
  description: string;
  roomName: string;
  deviceName: string;
};

export function getSafetyAlerts(
  devices: Device[],
  rooms: Room[],
  roomId?: string,
  previousAlerts: SafetyAlert[] = [],
): SafetyAlert[] {
  const roomNames = new Map(rooms.map((room) => [room.id, room.name]));
  const alerts: SafetyAlert[] = [];
  const previousById = new Map(previousAlerts.map((alert) => [alert.id, alert]));

  for (const device of devices) {
    if (roomId && device.roomId !== roomId) continue;
    const roomName = device.roomId
      ? roomNames.get(device.roomId) ?? "Unknown room"
      : "Unassigned";
    const type = device.type.toLowerCase();
    const isSensor =
      type.includes("sensor") || type.includes("detector");
    const lastReportedAt = device.settings.lastReportedAt;
    if (
      isSensor &&
      ((typeof device.status === "string" &&
        device.status.toLowerCase() === "offline") ||
        (lastReportedAt !== undefined &&
          Date.now() / 1000 - lastReportedAt > 5 * 60))
    ) {
      alerts.push({
        id: `${device.id}-offline`,
        severity: "warning",
        title: "Sensor is not reporting",
        description: "Check its connection and battery.",
        roomName,
        deviceName: device.name,
      });
    }

    if (device.settings.currentCo2 !== undefined) {
      const previous = previousById.get(`${device.id}-co2`);
      if (device.settings.currentCo2 >= 1_500) {
        alerts.push({
          id: `${device.id}-co2`,
          severity: "critical",
          title: "Very high carbon dioxide",
          description: `${device.settings.currentCo2} ppm — ventilate now.`,
          roomName,
          deviceName: device.name,
        });
      } else if (
        device.settings.currentCo2 >= 1_000 ||
        (previous && device.settings.currentCo2 > 900)
      ) {
        alerts.push({
          id: `${device.id}-co2`,
          severity: "warning",
          title: "Elevated carbon dioxide",
          description: `${device.settings.currentCo2} ppm — ventilate this room.`,
          roomName,
          deviceName: device.name,
        });
      }
    }

    if (device.settings.smokeDetected) {
      alerts.push({
        id: `${device.id}-smoke`,
        severity: "critical",
        title: "Smoke detected",
        description: "Check this room and follow local emergency guidance.",
        roomName,
        deviceName: device.name,
      });
    }

    if (device.settings.waterLeakDetected) {
      alerts.push({
        id: `${device.id}-leak`,
        severity: "critical",
        title: "Water leak detected",
        description: "Check the sensor and nearby plumbing.",
        roomName,
        deviceName: device.name,
      });
    }

    const temperature = device.settings.currentTemperature;
    const previousTemperature = previousById.get(`${device.id}-temperature`);
    if (temperature !== undefined && temperature >= 45) {
      alerts.push({
        id: `${device.id}-temperature`,
        severity: "critical",
        title: "Very high temperature",
        description: `${temperature.toFixed(1)}°C — check the room.`,
        roomName,
        deviceName: device.name,
      });
    } else if (
      temperature !== undefined &&
      (temperature >= 35 ||
        (previousTemperature && temperature >= 33))
    ) {
      alerts.push({
        id: `${device.id}-temperature`,
        severity: "warning",
        title: "High temperature",
        description: `${temperature.toFixed(1)}°C in this room.`,
        roomName,
        deviceName: device.name,
      });
    }

    const previousBattery = previousById.get(`${device.id}-battery`);
    if (
      device.settings.batteryLevel !== undefined &&
      (device.settings.batteryLevel < 15 ||
        (previousBattery && device.settings.batteryLevel < 20))
    ) {
      alerts.push({
        id: `${device.id}-battery`,
        severity: "warning",
        title: "Sensor battery is low",
        description: `${device.settings.batteryLevel}% battery remaining.`,
        roomName,
        deviceName: device.name,
      });
    }
  }

  return alerts;
}
