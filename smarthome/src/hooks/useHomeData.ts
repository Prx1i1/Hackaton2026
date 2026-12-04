import { useCallback, useEffect, useState } from "react";
import {
  createDevice,
  fetchHome,
  setAiAutomation,
  setDeviceSettings,
} from "../api/homeApi";
import type {
  Device,
  DeviceSettingsUpdate,
  NewDevice,
  Room,
} from "../types";

export function useHomeData() {
  const [rooms, setRooms] = useState<Room[]>([]);
  const [devices, setDevices] = useState<Device[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");
  const [automationEnabled, setAutomationEnabledState] = useState(false);
  const [automationPending, setAutomationPending] = useState(false);
  const [automationError, setAutomationError] = useState("");
  const [reloadKey, setReloadKey] = useState(0);

  const retry = useCallback(() => setReloadKey((key) => key + 1), []);

  useEffect(() => {
    const controller = new AbortController();

    async function loadHome() {
      setLoading(true);
      setError("");

      try {
        const result = await fetchHome(controller.signal);
        setRooms(result.rooms);
        setDevices(result.devices);
        setAutomationEnabledState(result.automationEnabled);
      } catch (loadError) {
        if (!controller.signal.aborted) {
          setError(
            loadError instanceof Error
              ? loadError.message
              : typeof loadError === "string"
                ? loadError
                : "Something went wrong while loading your home.",
          );
        }
      } finally {
        if (!controller.signal.aborted) setLoading(false);
      }
    }

    void loadHome();
    return () => controller.abort();
  }, [reloadKey]);

  const addDevice = useCallback(async (input: NewDevice) => {
    const device = await createDevice(input);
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
      setDevices((current) =>
        current.map((device) =>
          device.id === updatedDevice.id ? updatedDevice : device,
        ),
      );
      return updatedDevice;
    },
    [],
  );

  const changeAutomation = useCallback(async (enabled: boolean) => {
    setAutomationPending(true);
    setAutomationError("");
    try {
      const snapshot = await setAiAutomation(enabled);
      setRooms(snapshot.rooms);
      setDevices(snapshot.devices);
      setAutomationEnabledState(snapshot.automationEnabled);
    } catch (toggleError) {
      setAutomationError(
        toggleError instanceof Error
          ? toggleError.message
          : typeof toggleError === "string"
            ? toggleError
            : "Could not update AI auto-control.",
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
    retry,
    addDevice,
    updateDeviceSettings,
    automationEnabled,
    automationPending,
    automationError,
    changeAutomation,
  };
}
