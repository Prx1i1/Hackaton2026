import { useCallback, useEffect, useRef, useState } from "react";
import {
  createDevice,
  createRoom,
  createScene as createSceneApi,
  activateScene as activateSceneApi,
  removeScene as removeSceneApi,
  enableAllAiEverywhere,
  enableHeatingAiEverywhere,
  fetchHome,
  removeDevice,
  removeRoom,
  renameRoom as renameRoomApi,
  reorderRooms as reorderRoomsApi,
  setAiAutomation,
  setRoomAiAutomation,
  setRoomAiHold as setRoomAiHoldApi,
  setEnergyPrice as setEnergyPriceApi,
  setDemoScenario as setDemoScenarioApi,
  setTimeOverride as setTimeOverrideApi,
  setDeviceSettings,
  transferDeviceToRoom,
} from "../api/homeApi";
import type {
  AiCategory,
  Device,
  DeviceSettingsUpdate,
  NewDevice,
  Room,
  HomeSnapshot,
  DemoScenario,
  SceneSchedule,
} from "../types";

const HOME_REFRESH_INTERVAL_MS = 5_000;

function everyRoomHasAllAi(
  rooms: Room[],
  heatingRoomIds: string[],
  lightingRoomIds: string[],
) {
  return (
    rooms.length > 0 &&
    rooms.every(
      (room) =>
        heatingRoomIds.includes(room.id) && lightingRoomIds.includes(room.id),
    )
  );
}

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
  const [heatingAiRoomIds, setHeatingAiRoomIds] = useState<string[]>([]);
  const [lightingAiRoomIds, setLightingAiRoomIds] = useState<string[]>([]);
  const [localTime, setLocalTime] = useState("12:00");
  const [outdoorTemperature, setOutdoorTemperature] = useState(16.5);
  const [timeOverride, setTimeOverrideState] = useState<string | null>(null);
  const [scenes, setScenes] = useState<HomeSnapshot["scenes"]>([]);
  const [heatingHoldUntilByRoom, setHeatingHoldUntilByRoom] = useState<
    Record<string, number>
  >({});
  const [lightingHoldUntilByRoom, setLightingHoldUntilByRoom] = useState<
    Record<string, number>
  >({});
  const [energyPricePerKwh, setEnergyPricePerKwh] = useState(0.25);
  const [activeDemoScenario, setActiveDemoScenario] =
    useState<DemoScenario | null>(null);
  const [automationPending, setAutomationPending] = useState(false);
  const [automationError, setAutomationError] = useState("");
  const [timePending, setTimePending] = useState(false);
  const [timeError, setTimeError] = useState("");
  const [reloadKey, setReloadKey] = useState(0);
  const [refreshKey, setRefreshKey] = useState(0);
  const [refreshing, setRefreshing] = useState(false);

  const applySnapshot = useCallback((snapshot: HomeSnapshot) => {
    setRooms(snapshot.rooms);
    setDevices(snapshot.devices);
    setAutomationEnabledState(snapshot.automationEnabled);
    setHeatingAiRoomIds(snapshot.heatingAiRoomIds);
    setLightingAiRoomIds(snapshot.lightingAiRoomIds);
    setLocalTime(snapshot.localTime);
    setOutdoorTemperature(snapshot.outdoorTemperature);
    setTimeOverrideState(snapshot.timeOverride);
    setScenes(snapshot.scenes);
    setHeatingHoldUntilByRoom(snapshot.heatingHoldUntilByRoom);
    setLightingHoldUntilByRoom(snapshot.lightingHoldUntilByRoom);
    setEnergyPricePerKwh(snapshot.energyPricePerKwh);
    setActiveDemoScenario(snapshot.activeDemoScenario);
  }, []);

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
        applySnapshot(result);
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
  }, [applySnapshot, refreshKey, reloadKey]);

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
    const allRoomsHeatingEnabled =
      rooms.length > 0 && rooms.every((room) => heatingAiRoomIds.includes(room.id));
    const allRoomsLightingEnabled =
      rooms.length > 0 && rooms.every((room) => lightingAiRoomIds.includes(room.id));
    const room = await createRoom(name);
    mutationVersion.current += 1;
    setRooms((current) => [...current, room]);
    if (allRoomsHeatingEnabled) {
      setHeatingAiRoomIds((current) => [...current, room.id]);
    }
    if (allRoomsLightingEnabled) {
      setLightingAiRoomIds((current) => [...current, room.id]);
    }
    setAutomationEnabledState(allRoomsHeatingEnabled && allRoomsLightingEnabled);
    return room;
  }, [heatingAiRoomIds, lightingAiRoomIds, rooms]);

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
    applySnapshot(snapshot);
  }, []);

  const reorderRooms = useCallback(async (roomIds: string[]) => {
    const orderedRooms = await reorderRoomsApi(roomIds);
    mutationVersion.current += 1;
    setRooms(orderedRooms);
  }, []);

  const deleteDevice = useCallback(async (deviceId: string) => {
    const snapshot = await removeDevice(deviceId);
    mutationVersion.current += 1;
    applySnapshot(snapshot);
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
      let nextHeatingRoomIds = heatingAiRoomIds;
      let nextLightingRoomIds = lightingAiRoomIds;
      const manualHeatingChange =
        updates.targetTemperature !== undefined ||
        (updates.power !== undefined &&
          updatedDevice.settings.targetTemperature !== undefined);
      if (manualHeatingChange && updatedDevice.roomId) {
        nextHeatingRoomIds = heatingAiRoomIds.filter(
          (roomId) => roomId !== updatedDevice.roomId,
        );
        setHeatingAiRoomIds(nextHeatingRoomIds);
      }
      if (
        (updates.brightness !== undefined || updates.color !== undefined) &&
        updatedDevice.roomId
      ) {
        nextLightingRoomIds = lightingAiRoomIds.filter(
          (roomId) => roomId !== updatedDevice.roomId,
        );
        setLightingAiRoomIds(nextLightingRoomIds);
      }
      setAutomationEnabledState(
        everyRoomHasAllAi(rooms, nextHeatingRoomIds, nextLightingRoomIds),
      );
      return updatedDevice;
    },
    [heatingAiRoomIds, lightingAiRoomIds, rooms],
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
      applySnapshot(snapshot);
    } catch (toggleError) {
      setAutomationError(
        getErrorMessage(toggleError, "Could not update AI auto-control."),
      );
    } finally {
      setAutomationPending(false);
    }
  }, [applySnapshot]);

  const changeRoomAutomation = useCallback(
    async (roomId: string, category: AiCategory, enabled: boolean) => {
      setAutomationPending(true);
      setAutomationError("");
      try {
        const snapshot = await setRoomAiAutomation(roomId, category, enabled);
        mutationVersion.current += 1;
        applySnapshot(snapshot);
      } catch (toggleError) {
        setAutomationError(
          getErrorMessage(toggleError, "Could not update room AI control."),
        );
      } finally {
        setAutomationPending(false);
      }
    },
    [applySnapshot],
  );

  const enableHeatingEverywhere = useCallback(async () => {
    setAutomationPending(true);
    setAutomationError("");
    try {
      const snapshot = await enableHeatingAiEverywhere();
      mutationVersion.current += 1;
      applySnapshot(snapshot);
    } catch (enableError) {
      setAutomationError(
        getErrorMessage(enableError, "Could not enable heating AI everywhere."),
      );
    } finally {
      setAutomationPending(false);
    }
  }, [applySnapshot]);

  const enableAllTypesEverywhere = useCallback(async () => {
    setAutomationPending(true);
    setAutomationError("");
    try {
      const snapshot = await enableAllAiEverywhere();
      mutationVersion.current += 1;
      applySnapshot(snapshot);
    } catch (enableError) {
      setAutomationError(
        getErrorMessage(enableError, "Could not enable all AI types everywhere."),
      );
    } finally {
      setAutomationPending(false);
    }
  }, [applySnapshot]);

  const changeTimeOverride = useCallback(async (time: string | null) => {
    setTimePending(true);
    setTimeError("");
    try {
      const snapshot = await setTimeOverrideApi(time);
      mutationVersion.current += 1;
      applySnapshot(snapshot);
    } catch (changeError) {
      setTimeError(
        getErrorMessage(changeError, "Could not change the app time."),
      );
    } finally {
      setTimePending(false);
    }
  }, [applySnapshot]);

  const captureScene = useCallback(
    async (name: string, schedule: SceneSchedule | null) => {
      const scene = await createSceneApi(name, schedule);
      mutationVersion.current += 1;
      setScenes((current) => [...current, scene]);
      return scene;
    },
    [],
  );

  const activateScene = useCallback(async (sceneId: string) => {
    const snapshot = await activateSceneApi(sceneId);
    mutationVersion.current += 1;
    applySnapshot(snapshot);
  }, [applySnapshot]);

  const deleteScene = useCallback(async (sceneId: string) => {
    const snapshot = await removeSceneApi(sceneId);
    mutationVersion.current += 1;
    applySnapshot(snapshot);
  }, [applySnapshot]);

  const holdRoomAi = useCallback(
    async (roomId: string, category: AiCategory, durationMinutes: number) => {
      const snapshot = await setRoomAiHoldApi(roomId, category, durationMinutes);
      mutationVersion.current += 1;
      applySnapshot(snapshot);
    },
    [applySnapshot],
  );

  const updateEnergyPrice = useCallback(async (pricePerKwh: number) => {
    const snapshot = await setEnergyPriceApi(pricePerKwh);
    mutationVersion.current += 1;
    applySnapshot(snapshot);
  }, [applySnapshot]);

  const changeDemoScenario = useCallback(async (scenario: DemoScenario | null) => {
    const snapshot = await setDemoScenarioApi(scenario);
    mutationVersion.current += 1;
    applySnapshot(snapshot);
  }, [applySnapshot]);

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
    heatingAiRoomIds,
    lightingAiRoomIds,
    automationPending,
    automationError,
    changeAutomation,
    changeRoomAutomation,
    holdRoomAi,
    enableHeatingEverywhere,
    enableAllTypesEverywhere,
    localTime,
    outdoorTemperature,
    timeOverride,
    timePending,
    timeError,
    changeTimeOverride,
    scenes,
    captureScene,
    activateScene,
    deleteScene,
    heatingHoldUntilByRoom,
    lightingHoldUntilByRoom,
    energyPricePerKwh,
    updateEnergyPrice,
    activeDemoScenario,
    changeDemoScenario,
  };
}
