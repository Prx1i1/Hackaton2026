import { useState, type FormEvent } from "react";
import { Dialog } from "./Dialog";
import type { NewDevice, Room } from "../types";

type AddDeviceDialogProps = {
  rooms: Room[];
  onClose: () => void;
  onCreate: (device: NewDevice) => Promise<void>;
};

const DEVICE_TYPES = [
  "light",
  "switch",
  "thermostat",
  "humidifier",
  "blinds",
  "co2 sensor",
  "smoke detector",
  "water leak sensor",
  "speaker",
  "lock",
];

export function AddDeviceDialog({
  rooms,
  onClose,
  onCreate,
}: AddDeviceDialogProps) {
  const [name, setName] = useState("");
  const [type, setType] = useState(DEVICE_TYPES[0]);
  const [roomId, setRoomId] = useState<string | null>(rooms[0]?.id ?? null);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState("");

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const trimmedName = name.trim();
    if (!trimmedName) {
      setError("Enter a device name.");
      return;
    }

    setSaving(true);
    setError("");

    try {
      await onCreate({ name: trimmedName, type, roomId });
      onClose();
    } catch (createError) {
      setError(
        createError instanceof Error
          ? createError.message
          : typeof createError === "string"
            ? createError
          : "The device could not be added.",
      );
    } finally {
      setSaving(false);
    }
  }

  return (
    <Dialog onClose={onClose} title="Add a device">
      <form className="device-form" onSubmit={handleSubmit}>
        <label>
          Device name
          <input
            autoFocus
            maxLength={80}
            onChange={(event) => setName(event.currentTarget.value)}
            placeholder="e.g. Reading lamp"
            required
            value={name}
          />
        </label>
        <label>
          Device type
          <select
            onChange={(event) => setType(event.currentTarget.value)}
            value={type}
          >
            {DEVICE_TYPES.map((deviceType) => (
              <option key={deviceType} value={deviceType}>
                {deviceType.charAt(0).toUpperCase() + deviceType.slice(1)}
              </option>
            ))}
          </select>
        </label>
        <label>
          Room (optional)
          <select
            onChange={(event) =>
              setRoomId(event.currentTarget.value || null)
            }
            value={roomId ?? ""}
          >
            <option value="">Unassigned</option>
            {rooms.map((room) => (
              <option key={room.id} value={room.id}>
                {room.name}
              </option>
            ))}
          </select>
        </label>
        {error && (
          <p className="form-error" role="alert">
            {error}
          </p>
        )}
        <div className="dialog-actions">
          <button className="secondary-button" onClick={onClose} type="button">
            Cancel
          </button>
          <button className="primary-button" disabled={saving} type="submit">
            {saving ? "Adding…" : "Add device"}
          </button>
        </div>
      </form>
    </Dialog>
  );
}
