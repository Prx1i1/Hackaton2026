import { useCallback, useEffect, useState } from "react";
import { createDevice, fetchHome } from "../api/homeApi";
import type { Device, NewDevice, Room } from "../types";

export function useHomeData() {
  const [rooms, setRooms] = useState<Room[]>([]);
  const [devices, setDevices] = useState<Device[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");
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

  return { rooms, devices, loading, error, retry, addDevice };
}
