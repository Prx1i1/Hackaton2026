import { useCallback, useEffect, useRef, useState } from "react";
import {
  createDevice,
  fetchHome,
  setAiAutomation,
  setDeviceSettings,
  transferDeviceToRoom,
} from "../api/homeApi";
import type {
  Device,
  DeviceSettingsUpdate,
  NewDevice,
  Room,
} from "../types";

const HOME_REFRESH_INTERVAL_MS = 5_000;

function getErrorMessage(error: unknown, fallback: string) {
  if (error instanceof Error) return error.message;
  if (typeof error === "string") return error;
  return fallback;
}

export function useHomeData() {
  const mutationVersion = useRef(0);
  const [rooms, setRooms] = useState<Room[]>([]);
  const [devices, setDevices] = useState<Device[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");
  const [refreshError, setRefreshError] = useState("");
  const [automationEnabled, setAutomationEnabledState] = useState(false);
  const [automationPending, setAutomationPending] = useState(false);
  const [automationError, setAutomationError] = useState("");
  const [reloadKey, setReloadKey] = useState(0);

  const retry = useCallback(() => setReloadKey((key) => key + 1), []);

  useEffect(() => {
    const controller = new AbortController();
    let refreshInProgress = false;
    let hasLoadedSnapshot = false;

    async function loadHome(initialLoad: boolean) {
      if (refreshInProgress) return;
      refreshInProgress = true;
      if (initialLoad) {
        setLoading(true);
        setError("");
      }

      try {
        const requestVersion = mutationVersion.current;
        const result = await fetchHome(controller.signal);
        if (
          controller.signal.aborted ||
          requestVersion !== mutationVersion.current
        ) {
          return;
        }
        setRooms(result.rooms);
        setDevices(result.devices);
        setAutomationEnabledState(result.automationEnabled);
        hasLoadedSnapshot = true;
        setError("");
        setRefreshError("");
      } catch (loadError) {
        if (!controller.signal.aborted) {
          const message = getErrorMessage(
            loadError,
            "Something went wrong while refreshing your home.",
          );
          if (initialLoad || !hasLoadedSnapshot) setError(message);
          else setRefreshError(message);
        }
      } finally {
        refreshInProgress = false;
        if (initialLoad && !controller.signal.aborted) setLoading(false);
      }
    }

    void loadHome(true);
    const intervalId = window.setInterval(
      () => void loadHome(false),
      HOME_REFRESH_INTERVAL_MS,
    );
    return () => {
      window.clearInterval(intervalId);
      controller.abort();
    };
  }, [reloadKey]);

  const addDevice = useCallback(async (input: NewDevice) => {
    const device = await createDevice(input);
    mutationVersion.current += 1;
    setDevices((current) => [
      ...current.filter((item) => item.id !== device.id),
      device,
    ]);
    setRooms((current) =>
      current.map((room) =>
        room.id === device.roomId && !room.deviceIds.includes(device.id)
          ? { ...room, deviceIds: [...room.deviceIds, device.id] }
          : room,
      ),
    );
  }, []);

  const updateDeviceSettings = useCallback(
    async (deviceId: string, updates: DeviceSettingsUpdate) => {
      const updatedDevice = await setDeviceSettings(deviceId, updates);
      mutationVersion.current += 1;
      setDevices((current) =>
        current.map((device) =>
          device.id === updatedDevice.id ? updatedDevice : device,
        ),
      );
      return updatedDevice;
    },
    [],
  );

  const moveDevice = useCallback(
    async (deviceId: string, roomId: string) => {
      const currentDevice = devices.find((device) => device.id === deviceId);
      if (!currentDevice) throw new Error("The selected device no longer exists.");

      const updatedDevice = await transferDeviceToRoom(deviceId, roomId);
      mutationVersion.current += 1;
      setDevices((current) =>
        current.map((device) =>
          device.id === updatedDevice.id ? updatedDevice : device,
        ),
      );
      setRooms((current) =>
        current.map((room) => {
          let deviceIds = room.deviceIds;
          if (room.id === currentDevice.roomId) {
            deviceIds = deviceIds.filter((id) => id !== deviceId);
          }
          if (room.id === updatedDevice.roomId && !deviceIds.includes(deviceId)) {
            deviceIds = [...deviceIds, deviceId];
          }
          return deviceIds === room.deviceIds ? room : { ...room, deviceIds };
        }),
      );
      return updatedDevice;
    },
    [devices],
  );

  const changeAutomation = useCallback(async (enabled: boolean) => {
    setAutomationPending(true);
    setAutomationError("");
    try {
      const snapshot = await setAiAutomation(enabled);
      mutationVersion.current += 1;
      setRooms(snapshot.rooms);
      setDevices(snapshot.devices);
      setAutomationEnabledState(snapshot.automationEnabled);
    } catch (toggleError) {
      setAutomationError(
        getErrorMessage(toggleError, "Could not update AI auto-control."),
      );
    } finally {
      setAutomationPending(false);
    }
  }, []);

  return {
    rooms,
    devices,
    loading,
    error,
    refreshError,
    retry,
    addDevice,
    updateDeviceSettings,
    moveDevice,
    automationEnabled,
    automationPending,
    automationError,
    changeAutomation,
  };
}
