import type { Device, Room } from "../types";
import { deviceIcon, isActive, roomIcon, statusLabel } from "../utils/devices";
import "./RoomCard.css";

type RoomCardProps = {
  room: Room;
  devices: Device[];
  onSelectDevice: (device: Device) => void;
};

export function RoomCard({ room, devices, onSelectDevice }: RoomCardProps) {
  const activeCount = devices.filter((device) => isActive(device.status)).length;

  return (
    <article className="room-card">
      <div className="room-card-top">
        <span className="room-icon" aria-hidden="true">
          {roomIcon(room)}
        </span>
        <span className="room-card-count">
          {devices.length} {devices.length === 1 ? "device" : "devices"}
        </span>
      </div>
      <h3>{room.name}</h3>
      <p className="room-card-meta">
        {activeCount > 0 ? `${activeCount} active` : "All quiet"}
      </p>
      <div className="device-list">
        {devices.map((device) => (
          <button
            aria-label={`View ${device.name} details`}
            className="device-row"
            key={device.id}
            onClick={() => onSelectDevice(device)}
            type="button"
          >
            <span className="device-icon" aria-hidden="true">
              {deviceIcon(device.type)}
            </span>
            <span className="device-name">{device.name}</span>
            <span
              className={`device-state${isActive(device.status) ? " is-active" : ""}`}
            >
              {statusLabel(device.status)}
            </span>
          </button>
        ))}
        {devices.length === 0 && (
          <p className="no-devices">No devices in this room</p>
        )}
      </div>
    </article>
  );
}
