import type { Device, Room } from "../types";
import { getSafetyAlerts } from "../utils/safety";

type SafetyAlertsProps = {
  devices: Device[];
  rooms: Room[];
  roomId?: string;
};

export function SafetyAlerts({ devices, rooms, roomId }: SafetyAlertsProps) {
  const alerts = getSafetyAlerts(devices, rooms, roomId);

  return (
    <section
      aria-label={roomId ? "Room safety checks" : "Home safety checks"}
      aria-live="polite"
      className="safety-alerts"
    >
      <div className="safety-alerts-heading">
        <strong>{roomId ? "Room safety" : "Safety checks"}</strong>
        <span>
          {alerts.length === 0
            ? "All sensors normal"
            : `${alerts.length} ${alerts.length === 1 ? "alert" : "alerts"}`}
        </span>
      </div>
      {alerts.length === 0 ? (
        <p className="safety-clear">Smoke, leak, temperature, and air-quality readings are normal.</p>
      ) : (
        <div className="safety-alert-list">
          {alerts.map((alert) => (
            <article
              className={`safety-alert is-${alert.severity}`}
              key={alert.id}
              role={alert.severity === "critical" ? "alert" : "status"}
            >
              <span className="safety-alert-symbol" aria-hidden="true">
                {alert.severity === "critical" ? "!" : "△"}
              </span>
              <div>
                <strong>{alert.title}</strong>
                <p>
                  {alert.roomName} · {alert.deviceName}: {alert.description}
                </p>
              </div>
            </article>
          ))}
        </div>
      )}
    </section>
  );
}
