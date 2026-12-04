import { useEffect, useState, type FormEvent } from "react";
import type { Device, Room } from "../types";

type DeviceTransferControlProps = {
  device: Device;
  rooms: Room[];
  onMove: (deviceId: string, roomId: string) => Promise<void>;
};

function getErrorMessage(error: unknown) {
  if (error instanceof Error) return error.message;
  if (typeof error === "string") return error;
  return "Could not move this device.";
}

export function DeviceTransferControl({
  device,
  rooms,
  onMove,
}: DeviceTransferControlProps) {
  const otherRooms = rooms.filter((room) => room.id !== device.roomId);
  const firstOtherRoomId = otherRooms[0]?.id ?? "";
  const [isOpen, setIsOpen] = useState(false);
  const [roomId, setRoomId] = useState(firstOtherRoomId);
  const [moving, setMoving] = useState(false);
  const [error, setError] = useState("");

  useEffect(() => {
    setRoomId(firstOtherRoomId);
    setIsOpen(false);
    setError("");
  }, [device.roomId, firstOtherRoomId]);

  if (otherRooms.length === 0) return null;

  async function submitMove(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!roomId || roomId === device.roomId) return;

    setMoving(true);
    setError("");
    try {
      await onMove(device.id, roomId);
      setIsOpen(false);
    } catch (moveError) {
      setError(getErrorMessage(moveError));
    } finally {
      setMoving(false);
    }
  }

  return (
    <div className="device-transfer">
      {!isOpen ? (
        <button
          className="transfer-open-button"
          onClick={() => setIsOpen(true)}
          type="button"
        >
          Move to another room
        </button>
      ) : (
        <form className="transfer-form" onSubmit={submitMove}>
          <label>
            Move to
            <select
              onChange={(event) => setRoomId(event.currentTarget.value)}
              value={roomId}
            >
              {otherRooms.map((room) => (
                <option key={room.id} value={room.id}>
                  {room.name}
                </option>
              ))}
            </select>
          </label>
          <div className="transfer-actions">
            <button
              className="secondary-button"
              onClick={() => {
                setError("");
                setIsOpen(false);
              }}
              type="button"
            >
              Cancel
            </button>
            <button className="primary-button" disabled={moving} type="submit">
              {moving ? "Moving…" : "Move device"}
            </button>
          </div>
          {error && (
            <p className="device-control-error" role="alert">
              {error}
            </p>
          )}
        </form>
      )}
    </div>
  );
}
