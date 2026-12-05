import { Dialog } from "./Dialog";
import { DeviceControls } from "./DeviceControls";
import { DeviceOptionsMenu } from "./DeviceOptionsMenu";
import { AiAutomationToggle } from "./AiAutomationToggle";
import { SafetyAlerts } from "./SafetyAlerts";
import { TemperatureHistory } from "./TemperatureHistory";
import type { AiCategory, Device, DeviceSettingsUpdate, Room } from "../types";
import type { SafetyAlertEvent } from "../hooks/useSafetyMonitor";
import type { SafetyAlert } from "../utils/safety";
import { deviceIcon, isActive, roomIcon, statusLabel } from "../utils/devices";

type RoomDetailsDialogProps = {
  room: Room;
  devices: Device[];
  rooms: Room[];
  onClose: () => void;
  onUpdateDevice: (
    deviceId: string,
    updates: DeviceSettingsUpdate,
  ) => Promise<void>;
  onMoveDevice: (deviceId: string, roomId: string) => Promise<void>;
  onDeleteDevice: (deviceId: string) => Promise<void>;
  heatingAiEnabled: boolean;
  lightingAiEnabled: boolean;
  aiPending: boolean;
  aiError: string;
  onChangeAi: (category: AiCategory, enabled: boolean) => void;
  onHoldAi: (category: AiCategory, durationMinutes: number) => void;
  heatingHoldUntil?: number;
  lightingHoldUntil?: number;
  localTime: string;
  outdoorTemperature: number;
  energyPricePerKwh: number;
  safetyAlerts: SafetyAlert[];
  safetyEvents: SafetyAlertEvent[];
  onAcknowledgeSafetyAlert: (eventId: string) => void;
  notificationsEnabled: boolean;
  notificationError: string;
  onEnableNotifications: () => void;
  onDisableNotifications: () => void;
};

export function RoomDetailsDialog({
  room,
  devices,
  rooms,
  onClose,
  onUpdateDevice,
  onMoveDevice,
  onDeleteDevice,
  heatingAiEnabled,
  lightingAiEnabled,
  aiPending,
  aiError,
  onChangeAi,
  onHoldAi,
  heatingHoldUntil,
  lightingHoldUntil,
  localTime,
  outdoorTemperature,
  energyPricePerKwh,
  safetyAlerts,
  safetyEvents,
  onAcknowledgeSafetyAlert,
  notificationsEnabled,
  notificationError,
  onEnableNotifications,
  onDisableNotifications,
}: RoomDetailsDialogProps) {
  const activeCount = devices.filter((device) => isActive(device.status)).length;
  const thermostat = devices.find(
    (device) => device.settings.currentTemperature !== undefined,
  );

  return (
    <Dialog
      onClose={onClose}
      panelClassName="room-dialog-panel"
      title={room.name}
    >
      <div className="room-dialog-summary">
        <span className="room-icon room-dialog-icon" aria-hidden="true">
          {roomIcon(room)}
        </span>
        <div className="room-summary-stat">
          <span>Appliances</span>
          <strong>{devices.length}</strong>
        </div>
        <div className="room-summary-stat">
          <span>Active</span>
          <strong>{activeCount}</strong>
        </div>
        {thermostat?.settings.currentTemperature !== undefined && (
          <div className="room-summary-stat">
            <span>Room temperature</span>
            <strong>
              {thermostat.settings.currentTemperature.toFixed(1)}°C
            </strong>
          </div>
        )}
        {thermostat?.settings.currentHumidity !== undefined && (
          <div className="room-summary-stat">
            <span>Humidity</span>
            <strong>{thermostat.settings.currentHumidity}%</strong>
          </div>
        )}
      </div>

      <SafetyAlerts
        alerts={safetyAlerts}
        events={safetyEvents}
        notificationsEnabled={notificationsEnabled}
        notificationError={notificationError}
        onAcknowledge={onAcknowledgeSafetyAlert}
        onDisableNotifications={onDisableNotifications}
        onEnableNotifications={onEnableNotifications}
        roomId={room.id}
        rooms={rooms}
      />
      <TemperatureHistory
        energyPricePerKwh={energyPricePerKwh}
        roomId={room.id}
      />
      <div className="room-ai-controls">
        <div>
          <AiAutomationToggle
            enabled={heatingAiEnabled}
            error={aiError}
            label={`Temperature preference AI · ${room.name}`}
            note="Learns desired temperatures from time and humidity"
            onChange={(enabled) => onChangeAi("heating", enabled)}
            pending={aiPending}
          />
          {thermostat?.settings.targetTemperature !== undefined && (
            <p className="ai-explanation">
              {heatingAiEnabled
                ? `AI setpoint ${thermostat.settings.targetTemperature.toFixed(1)}°C. It considers indoor temperature, outdoor temperature (${outdoorTemperature.toFixed(1)}°C), humidity, and ${localTime}.`
                : `Manual setpoint ${thermostat.settings.targetTemperature.toFixed(1)}°C.`}
            </p>
          )}
          {heatingHoldUntil && heatingHoldUntil * 1000 > Date.now() ? (
            <p className="ai-hold-status">
              Held until {new Date(heatingHoldUntil * 1000).toLocaleTimeString([], {
                hour: "2-digit",
                minute: "2-digit",
              })}
              <button
                disabled={aiPending}
                onClick={() => onHoldAi("heating", 0)}
                type="button"
              >
                Resume now
              </button>
            </p>
          ) : heatingAiEnabled ? (
            <button
              className="ai-hold-button"
              disabled={aiPending}
              onClick={() => onHoldAi("heating", 60)}
              type="button"
            >
              Hold heating AI for 1 hour
            </button>
          ) : null}
        </div>
        <div>
          <AiAutomationToggle
            enabled={lightingAiEnabled}
            error={aiError}
            label={`Lighting AI · ${room.name}`}
            note="Uses local time to set level and color"
            onChange={(enabled) => onChangeAi("lighting", enabled)}
            pending={aiPending}
          />
          {lightingHoldUntil && lightingHoldUntil * 1000 > Date.now() ? (
            <p className="ai-hold-status">
              Held until {new Date(lightingHoldUntil * 1000).toLocaleTimeString([], {
                hour: "2-digit",
                minute: "2-digit",
              })}
              <button
                disabled={aiPending}
                onClick={() => onHoldAi("lighting", 0)}
                type="button"
              >
                Resume now
              </button>
            </p>
          ) : lightingAiEnabled ? (
            <button
              className="ai-hold-button"
              disabled={aiPending}
              onClick={() => onHoldAi("lighting", 60)}
              type="button"
            >
              Hold lighting AI for 1 hour
            </button>
          ) : null}
          {lightingAiEnabled &&
            devices.some((device) => device.settings.brightness !== undefined) && (
              <p className="ai-explanation">
                AI uses {localTime} to select light level and color. The current
                room level is{" "}
                {devices.find((device) => device.settings.brightness !== undefined)
                  ?.settings.brightness ?? 0}
                %.
              </p>
            )}
        </div>
      </div>

      <div className="room-appliance-heading">
        <h3>Appliances</h3>
        <span>Controls update the mock home immediately</span>
      </div>
      {devices.length === 0 ? (
        <div className="room-empty-state">
          <strong>This room is empty</strong>
          <p>Add a device and choose this room to see it here.</p>
        </div>
      ) : (
        <div className="room-appliance-grid">
          {devices.map((device) => (
            <article className="room-appliance-card" key={device.id}>
              <div className="appliance-heading">
                <span className="device-details-icon" aria-hidden="true">
                  {deviceIcon(device.type)}
                </span>
                <div>
                  <h4>{device.name}</h4>
                  <span>{device.type}</span>
                </div>
                <span
                  className={`device-details-status${isActive(device.status) ? " is-active" : ""}`}
                >
                  <span />
                  {statusLabel(device.status)}
                </span>
                <DeviceOptionsMenu
                  device={device}
                  onDelete={onDeleteDevice}
                  onMove={onMoveDevice}
                  rooms={rooms}
                />
              </div>
              {(device.settings.currentCo2 !== undefined ||
                device.settings.smokeDetected !== undefined ||
                device.settings.waterLeakDetected !== undefined ||
                device.settings.batteryLevel !== undefined) && (
                <div className="sensor-reading-list">
                  {device.settings.currentCo2 !== undefined && (
                    <span>CO₂ {device.settings.currentCo2} ppm</span>
                  )}
                  {device.settings.smokeDetected !== undefined && (
                    <span>
                      Smoke {device.settings.smokeDetected ? "detected" : "clear"}
                    </span>
                  )}
                  {device.settings.waterLeakDetected !== undefined && (
                    <span>
                      Leak{" "}
                      {device.settings.waterLeakDetected ? "detected" : "clear"}
                    </span>
                  )}
                  {device.settings.batteryLevel !== undefined && (
                    <span>Battery {device.settings.batteryLevel}%</span>
                  )}
                </div>
              )}
              <DeviceControls device={device} onSave={onUpdateDevice} />
            </article>
          ))}
        </div>
      )}
    </Dialog>
  );
}
