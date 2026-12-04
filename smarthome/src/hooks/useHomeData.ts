import { useCallback, useEffect, useRef, useState } from "react";
import {
  createDevice,
  createRoom,
  fetchHome,
  removeDevice,
  removeRoom,
  renameRoom as renameRoomApi,
  reorderRooms as reorderRoomsApi,
  setAiAutomation,
  setRoomAiAutomation,
  setTimeOverride as setTimeOverrideApi,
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
  const hasLoadedSnapshot = useRef(false);
  const [rooms, setRooms] = useState<Room[]>([]);
  const [devices, setDevices] = useState<Device[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");
  const [refreshError, setRefreshError] = useState("");
  const [automationEnabled, setAutomationEnabledState] = useState(false);
  const [automatedRoomIds, setAutomatedRoomIds] = useState<string[]>([]);
  const [localTime, setLocalTime] = useState("12:00");
  const [timeOverride, setTimeOverrideState] = useState<string | null>(null);
  const [automationPending, setAutomationPending] = useState(false);
  const [automationError, setAutomationError] = useState("");
  const [timePending, setTimePending] = useState(false);
  const [timeError, setTimeError] = useState("");
  const [reloadKey, setReloadKey] = useState(0);
  const [refreshKey, setRefreshKey] = useState(0);
  const [refreshing, setRefreshing] = useState(false);

  const retry = useCallback(() => setReloadKey((key) => key + 1), []);
  const refreshHome = useCallback(() => setRefreshKey((key) => key + 1), []);

  useEffect(() => {
    const controller = new AbortController();
    let refreshInProgress = false;

    async function loadHome(initialLoad: boolean) {
      if (refreshInProgress) return;
      refreshInProgress = true;
      if (initialLoad) {
        setLoading(true);
        setError("");
      } else {
        setRefreshing(true);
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
        setAutomatedRoomIds(result.automatedRoomIds);
        setLocalTime(result.localTime);
        setTimeOverrideState(result.timeOverride);
        hasLoadedSnapshot.current = true;
        setError("");
        setRefreshError("");
      } catch (loadError) {
        if (!controller.signal.aborted) {
          const message = getErrorMessage(
            loadError,
            "Something went wrong while refreshing your home.",
          );
          if (initialLoad || !hasLoadedSnapshot.current) setError(message);
          else setRefreshError(message);
        }
      } finally {
        refreshInProgress = false;
        if (!controller.signal.aborted) {
          if (initialLoad) setLoading(false);
          setRefreshing(false);
        }
      }
    }

    void loadHome(!hasLoadedSnapshot.current);
    const intervalId = window.setInterval(
      () => void loadHome(false),
      HOME_REFRESH_INTERVAL_MS,
    );
    return () => {
      window.clearInterval(intervalId);
      controller.abort();
    };
  }, [refreshKey, reloadKey]);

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

  const addRoom = useCallback(async (name: string) => {
    const allRoomsAutomated =
      rooms.length > 0 && rooms.every((room) => automatedRoomIds.includes(room.id));
    const room = await createRoom(name);
    mutationVersion.current += 1;
    setRooms((current) => [...current, room]);
    if (allRoomsAutomated) {
      setAutomatedRoomIds((current) => [...current, room.id]);
    }
    return room;
  }, [automatedRoomIds, rooms]);

  const renameRoom = useCallback(async (roomId: string, name: string) => {
    const room = await renameRoomApi(roomId, name);
    mutationVersion.current += 1;
    setRooms((current) =>
      current.map((item) => (item.id === room.id ? room : item)),
    );
    return room;
  }, []);

  const deleteRoom = useCallback(async (roomId: string) => {
    const snapshot = await removeRoom(roomId);
    mutationVersion.current += 1;
    setRooms(snapshot.rooms);
    setDevices(snapshot.devices);
    setAutomationEnabledState(snapshot.automationEnabled);
    setAutomatedRoomIds(snapshot.automatedRoomIds);
    setLocalTime(snapshot.localTime);
    setTimeOverrideState(snapshot.timeOverride);
  }, []);

  const reorderRooms = useCallback(async (roomIds: string[]) => {
    const orderedRooms = await reorderRoomsApi(roomIds);
    mutationVersion.current += 1;
    setRooms(orderedRooms);
  }, []);

  const deleteDevice = useCallback(async (deviceId: string) => {
    const snapshot = await removeDevice(deviceId);
    mutationVersion.current += 1;
    setRooms(snapshot.rooms);
    setDevices(snapshot.devices);
    setAutomationEnabledState(snapshot.automationEnabled);
    setAutomatedRoomIds(snapshot.automatedRoomIds);
    setLocalTime(snapshot.localTime);
    setTimeOverrideState(snapshot.timeOverride);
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
      if (updates.targetTemperature !== undefined && updatedDevice.roomId) {
        const nextRoomIds = automatedRoomIds.filter(
          (roomId) => roomId !== updatedDevice.roomId,
        );
        setAutomatedRoomIds(nextRoomIds);
        setAutomationEnabledState(
          rooms.length > 0 && rooms.every((room) => nextRoomIds.includes(room.id)),
        );
      }
      return updatedDevice;
    },
    [automatedRoomIds, rooms],
  );

  const moveDevice = useCallback(
    async (deviceId: string, roomId: string | null) => {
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
      setAutomatedRoomIds(snapshot.automatedRoomIds);
      setLocalTime(snapshot.localTime);
      setTimeOverrideState(snapshot.timeOverride);
    } catch (toggleError) {
      setAutomationError(
        getErrorMessage(toggleError, "Could not update AI auto-control."),
      );
    } finally {
      setAutomationPending(false);
    }
  }, []);

  const changeRoomAutomation = useCallback(
    async (roomId: string, enabled: boolean) => {
      setAutomationPending(true);
      setAutomationError("");
      try {
        const snapshot = await setRoomAiAutomation(roomId, enabled);
        mutationVersion.current += 1;
        setRooms(snapshot.rooms);
        setDevices(snapshot.devices);
        setAutomationEnabledState(snapshot.automationEnabled);
        setAutomatedRoomIds(snapshot.automatedRoomIds);
        setLocalTime(snapshot.localTime);
        setTimeOverrideState(snapshot.timeOverride);
      } catch (toggleError) {
        setAutomationError(
          getErrorMessage(toggleError, "Could not update room AI control."),
        );
      } finally {
        setAutomationPending(false);
      }
    },
    [],
  );

  const changeTimeOverride = useCallback(async (time: string | null) => {
    setTimePending(true);
    setTimeError("");
    try {
      const snapshot = await setTimeOverrideApi(time);
      mutationVersion.current += 1;
      setRooms(snapshot.rooms);
      setDevices(snapshot.devices);
      setAutomationEnabledState(snapshot.automationEnabled);
      setAutomatedRoomIds(snapshot.automatedRoomIds);
      setLocalTime(snapshot.localTime);
      setTimeOverrideState(snapshot.timeOverride);
    } catch (changeError) {
      setTimeError(
        getErrorMessage(changeError, "Could not change the app time."),
      );
    } finally {
      setTimePending(false);
    }
  }, []);

  return {
    rooms,
    devices,
    loading,
    refreshing,
    error,
    refreshError,
    retry,
    refreshHome,
    addDevice,
    addRoom,
    renameRoom,
    deleteRoom,
    reorderRooms,
    deleteDevice,
    updateDeviceSettings,
    moveDevice,
    automationEnabled,
    automatedRoomIds,
    automationPending,
    automationError,
    changeAutomation,
    changeRoomAutomation,
    localTime,
    timeOverride,
    timePending,
    timeError,
    changeTimeOverride,
  };
}
