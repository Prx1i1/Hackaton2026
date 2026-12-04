import { useEffect, useState, type FormEvent } from "react";
import type { Device, Room } from "../types";

type DeviceOptionsMenuProps = {
  device: Device;
  rooms: Room[];
  onMove: (deviceId: string, roomId: string) => Promise<void>;
  onDelete: (deviceId: string) => Promise<void>;
};

function getErrorMessage(error: unknown) {
  if (error instanceof Error) return error.message;
  if (typeof error === "string") return error;
  return "Could not move this device.";
}

export function DeviceOptionsMenu({
  device,
  rooms,
  onMove,
  onDelete,
}: DeviceOptionsMenuProps) {
  const otherRooms = rooms.filter((room) => room.id !== device.roomId);
  const firstOtherRoomId = otherRooms[0]?.id ?? "";
  const [menuOpen, setMenuOpen] = useState(false);
  const [isMoving, setIsMoving] = useState(false);
  const [confirmDelete, setConfirmDelete] = useState(false);
  const [roomId, setRoomId] = useState(firstOtherRoomId);
  const [moving, setMoving] = useState(false);
  const [deleting, setDeleting] = useState(false);
  const [error, setError] = useState("");

  useEffect(() => {
    setRoomId(firstOtherRoomId);
    setIsMoving(false);
    setError("");
  }, [device.roomId, firstOtherRoomId]);

  async function submitMove(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!roomId || roomId === device.roomId) {
      setError("Choose another room.");
      return;
    }

    setMoving(true);
    setError("");
    try {
      await onMove(device.id, roomId);
      setIsMoving(false);
    } catch (moveError) {
      setError(getErrorMessage(moveError));
    } finally {
      setMoving(false);
    }
  }

  async function deleteSelectedDevice() {
    setDeleting(true);
    setError("");
    try {
      await onDelete(device.id);
      setConfirmDelete(false);
    } catch (deleteError) {
      setError(
        deleteError instanceof Error
          ? deleteError.message
          : typeof deleteError === "string"
            ? deleteError
            : "Could not delete this device.",
      );
    } finally {
      setDeleting(false);
    }
  }

  return (
    <div className="device-options">
      <button
        aria-expanded={menuOpen}
        aria-haspopup="menu"
        aria-label={`Options for ${device.name}`}
        className="device-options-button"
        onClick={() => setMenuOpen((open) => !open)}
        type="button"
      >
        ⋯
      </button>
      {menuOpen && (
        <div className="device-options-menu" role="menu">
          <button
            disabled={otherRooms.length === 0}
            onClick={() => {
              setMenuOpen(false);
              setIsMoving(true);
              setConfirmDelete(false);
              setError("");
            }}
            role="menuitem"
            type="button"
          >
            Move to another room
          </button>
          <button
            className="device-options-delete"
            onClick={() => {
              setMenuOpen(false);
              setConfirmDelete(true);
              setIsMoving(false);
              setError("");
            }}
            role="menuitem"
            type="button"
          >
            Delete device
          </button>
        </div>
      )}
      {isMoving && (
        <form className="device-options-panel transfer-form" onSubmit={submitMove}>
          <label>
            Move {device.name} to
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
              onClick={() => setIsMoving(false)}
              type="button"
            >
              Cancel
            </button>
            <button className="primary-button" disabled={moving} type="submit">
              {moving ? "Moving…" : "Move device"}
            </button>
          </div>
        </form>
      )}
      {confirmDelete && (
        <div className="device-options-panel">
          <p>Delete {device.name}? This cannot be undone.</p>
          <div className="transfer-actions">
            <button
              className="secondary-button"
              onClick={() => setConfirmDelete(false)}
              type="button"
            >
              Cancel
            </button>
            <button
              className="danger-button"
              disabled={deleting}
              onClick={() => void deleteSelectedDevice()}
              type="button"
            >
              {deleting ? "Deleting…" : "Delete device"}
            </button>
          </div>
        </div>
      )}
      {error && (
        <p className="device-control-error options-error" role="alert">
          {error}
        </p>
      )}
    </div>
  );
}
