import { useCallback, useEffect, useRef, useState } from "react";
import { isTauri } from "@tauri-apps/api/core";
import {
  isPermissionGranted,
  requestPermission,
  sendNotification,
} from "@tauri-apps/plugin-notification";
import type { Device, Room } from "../types";
import { getSafetyAlerts, type SafetyAlert } from "../utils/safety";

const HISTORY_KEY = "haven-safety-history";
const NOTIFICATIONS_KEY = "haven-desktop-notifications";
const MAX_ALERT_EVENTS = 200;

export type SafetyAlertEvent = {
  eventId: string;
  alert: SafetyAlert;
  firstSeenAt: number;
  lastSeenAt: number;
  resolvedAt: number | null;
  acknowledged: boolean;
};

function isSafetyAlert(value: unknown): value is SafetyAlert {
  if (typeof value !== "object" || value === null) return false;
  const alert = value as Record<string, unknown>;
  return (
    typeof alert.id === "string" &&
    (alert.severity === "warning" || alert.severity === "critical") &&
    typeof alert.title === "string" &&
    typeof alert.description === "string" &&
    typeof alert.roomName === "string" &&
    typeof alert.deviceName === "string"
  );
}

function loadEvents(): SafetyAlertEvent[] {
  try {
    const stored = localStorage.getItem(HISTORY_KEY);
    if (!stored) return [];
    const parsed: unknown = JSON.parse(stored);
    if (!Array.isArray(parsed)) return [];
    return parsed.filter(
      (event): event is SafetyAlertEvent =>
        typeof event === "object" &&
        event !== null &&
        typeof (event as SafetyAlertEvent).eventId === "string" &&
        isSafetyAlert((event as SafetyAlertEvent).alert) &&
        typeof (event as SafetyAlertEvent).firstSeenAt === "number" &&
        typeof (event as SafetyAlertEvent).lastSeenAt === "number" &&
        ((event as SafetyAlertEvent).resolvedAt === null ||
          typeof (event as SafetyAlertEvent).resolvedAt === "number") &&
        typeof (event as SafetyAlertEvent).acknowledged === "boolean",
    );
  } catch (error) {
    console.error("Could not load safety alert history.", error);
    return [];
  }
}

function loadNotificationsEnabled() {
  try {
    return localStorage.getItem(NOTIFICATIONS_KEY) === "enabled";
  } catch (error) {
    console.error("Could not load notification preference.", error);
    return false;
  }
}

export function useSafetyMonitor(devices: Device[], rooms: Room[]) {
  const [events, setEvents] = useState(loadEvents);
  const eventsRef = useRef(events);
  const [activeAlerts, setActiveAlerts] = useState<SafetyAlert[]>(() =>
    events.filter((event) => event.resolvedAt === null).map((event) => event.alert),
  );
  const activeAlertsRef = useRef(activeAlerts);
  const [notificationsEnabled, setNotificationsEnabled] = useState(
    loadNotificationsEnabled,
  );
  const notificationsEnabledRef = useRef(notificationsEnabled);
  const [notificationError, setNotificationError] = useState("");

  useEffect(() => {
    notificationsEnabledRef.current = notificationsEnabled;
  }, [notificationsEnabled]);

  useEffect(() => {
    try {
      localStorage.setItem(HISTORY_KEY, JSON.stringify(events));
    } catch (error) {
      console.error("Could not save safety alert history.", error);
    }
  }, [events]);

  useEffect(() => {
    const nextAlerts = getSafetyAlerts(
      devices,
      rooms,
      undefined,
      activeAlertsRef.current,
    );
    const nextById = new Map(nextAlerts.map((alert) => [alert.id, alert]));
    const previousById = new Map(
      activeAlertsRef.current.map((alert) => [alert.id, alert]),
    );
    const now = Date.now();
    let updatedEvents = eventsRef.current.map((event) => {
      if (event.resolvedAt !== null) return event;
      const currentAlert = nextById.get(event.alert.id);
      return currentAlert
        ? { ...event, alert: currentAlert, lastSeenAt: now }
        : { ...event, resolvedAt: now };
    });

    for (const alert of nextAlerts) {
      if (previousById.has(alert.id)) continue;
      const event: SafetyAlertEvent = {
        eventId: `${alert.id}-${now}`,
        alert,
        firstSeenAt: now,
        lastSeenAt: now,
        resolvedAt: null,
        acknowledged: false,
      };
      updatedEvents = [...updatedEvents, event].slice(-MAX_ALERT_EVENTS);
      if (notificationsEnabledRef.current) notify(alert);
    }

    eventsRef.current = updatedEvents;
    activeAlertsRef.current = nextAlerts;
    setEvents(updatedEvents);
    setActiveAlerts(nextAlerts);
  }, [devices, rooms]);

  const acknowledge = useCallback((eventId: string) => {
    const updatedEvents = eventsRef.current.map((event) =>
      event.eventId === eventId ? { ...event, acknowledged: true } : event,
    );
    eventsRef.current = updatedEvents;
    setEvents(updatedEvents);
  }, []);

  const enableNotifications = useCallback(async () => {
    setNotificationError("");
    try {
      let granted = false;
      if (isTauri()) {
        granted = await isPermissionGranted();
        if (!granted) granted = (await requestPermission()) === "granted";
      } else if ("Notification" in window) {
        granted =
          Notification.permission === "granted" ||
          (await Notification.requestPermission()) === "granted";
      }
      if (!granted) {
        setNotificationError("Desktop notification permission was not granted.");
        return false;
      }
      try {
        localStorage.setItem(NOTIFICATIONS_KEY, "enabled");
      } catch (error) {
        console.error("Could not save notification preference.", error);
      }
      setNotificationsEnabled(true);
      return true;
    } catch (error) {
      const message =
        error instanceof Error ? error.message : "Could not enable notifications.";
      setNotificationError(message);
      return false;
    }
  }, []);

  const disableNotifications = useCallback(() => {
    try {
      localStorage.setItem(NOTIFICATIONS_KEY, "disabled");
    } catch (error) {
      console.error("Could not save notification preference.", error);
    }
    setNotificationsEnabled(false);
    setNotificationError("");
  }, []);

  function notify(alert: SafetyAlert) {
    if (isTauri()) {
      void isPermissionGranted()
        .then((granted) => {
          if (granted) {
            sendNotification({
              title: alert.title,
              body: `${alert.roomName} · ${alert.deviceName}: ${alert.description}`,
            });
          }
        })
        .catch((error: unknown) =>
          console.error("Could not send desktop safety notification.", error),
        );
    } else if ("Notification" in window && Notification.permission === "granted") {
      new Notification(alert.title, {
        body: `${alert.roomName} · ${alert.deviceName}: ${alert.description}`,
      });
    }
  }

  return {
    activeAlerts,
    events,
    acknowledge,
    notificationsEnabled,
    notificationError,
    enableNotifications,
    disableNotifications,
  };
}
