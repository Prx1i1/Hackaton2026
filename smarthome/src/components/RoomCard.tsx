import type { Device, Room } from "../types";
import { deviceIcon, isActive, roomIcon, statusLabel } from "../utils/devices";
import "./RoomCard.css";

type RoomCardProps = {
  room: Room;
  devices: Device[];
  heatingAiEnabled: boolean;
  lightingAiEnabled: boolean;
  onSelectRoom: (room: Room) => void;
};

export function RoomCard({
  room,
  devices,
  heatingAiEnabled,
  lightingAiEnabled,
  onSelectRoom,
}: RoomCardProps) {
  const activeCount = devices.filter((device) => isActive(device.status)).length;
  const climateDevice = devices.find(
    (device) =>
      device.settings.currentTemperature !== undefined ||
      device.settings.currentHumidity !== undefined,
  );

  return (
    <article
      aria-label={`Open ${room.name} room and its devices`}
      className="room-card room-card-open"
      onClick={() => onSelectRoom(room)}
      onKeyDown={(event) => {
        if (event.key === "Enter" || event.key === " ") {
          event.preventDefault();
          onSelectRoom(room);
        }
      }}
      role="button"
      tabIndex={0}
    >
      <div className="room-card-overview">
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
        <div className="room-ai-indicators">
          <span className={`room-ai-indicator${heatingAiEnabled ? " is-enabled" : ""}`}>
            Preference AI {heatingAiEnabled ? "on" : "off"}
          </span>
          <span className={`room-ai-indicator${lightingAiEnabled ? " is-enabled" : ""}`}>
            Light AI {lightingAiEnabled ? "on" : "off"}
          </span>
        </div>
        <div className="room-climate-strip" aria-label="Room climate">
          <span>
            <span aria-hidden="true">⌁</span>
            {climateDevice?.settings.currentTemperature !== undefined
              ? `${climateDevice.settings.currentTemperature.toFixed(1)}°C`
              : "—°C"}
          </span>
          <span>
            <span aria-hidden="true">◌</span>
            {climateDevice?.settings.currentHumidity !== undefined
              ? `${climateDevice.settings.currentHumidity}%`
              : "—%"}
          </span>
        </div>
      </div>
      <div className="device-list">
        {devices.map((device) => (
          <div className="device-row" key={device.id}>
            <span className="device-icon" aria-hidden="true">
              {deviceIcon(device.type)}
            </span>
            <span className="device-name">{device.name}</span>
            <span
              className={`device-state${isActive(device.status) ? " is-active" : ""}`}
            >
              {statusLabel(device.status)}
            </span>
          </div>
        ))}
        {devices.length === 0 && (
          <p className="no-devices">No devices in this room</p>
        )}
      </div>
    </article>
  );
}
