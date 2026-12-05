import type { Room } from "../types";
import type { SafetyAlertEvent } from "../hooks/useSafetyMonitor";
import type { SafetyAlert } from "../utils/safety";

type SafetyAlertsProps = {
  alerts: SafetyAlert[];
  events: SafetyAlertEvent[];
  rooms: Room[];
  roomId?: string;
  notificationsEnabled: boolean;
  notificationError: string;
  onAcknowledge: (eventId: string) => void;
  onViewHistory?: () => void;
  onEnableNotifications: () => void;
  onDisableNotifications: () => void;
};

export function SafetyAlerts({
  alerts,
  events,
  rooms,
  roomId,
  notificationsEnabled,
  notificationError,
  onAcknowledge,
  onViewHistory,
  onEnableNotifications,
  onDisableNotifications,
}: SafetyAlertsProps) {
  const roomName = rooms.find((room) => room.id === roomId)?.name;
  const visibleAlerts = roomId
    ? alerts.filter((alert) => alert.roomName === roomName)
    : alerts;

  return (
    <section
      aria-label={roomId ? "Room safety checks" : "Home safety checks"}
      aria-live="polite"
      className="safety-alerts"
    >
      <div className="safety-alerts-heading">
        <strong>{roomId ? "Room safety" : "Safety checks"}</strong>
        <span>
          {visibleAlerts.length === 0
            ? "All sensors normal"
            : `${visibleAlerts.length} ${visibleAlerts.length === 1 ? "alert" : "alerts"}`}
        </span>
        {!roomId && onViewHistory && (
          <button
            className="overview-history-button"
            onClick={onViewHistory}
            type="button"
          >
            History
          </button>
        )}
        {!roomId && (
          <button
            className="notification-preference"
            onClick={
              notificationsEnabled
                ? onDisableNotifications
                : onEnableNotifications
            }
            type="button"
          >
            {notificationsEnabled
              ? "Desktop alerts on"
              : "Enable desktop alerts"}
          </button>
        )}
      </div>
      {notificationError && !roomId && (
        <p className="notification-error" role="status">
          {notificationError}
        </p>
      )}
      {visibleAlerts.length === 0 ? (
        <p className="safety-clear">Smoke, leak, temperature, and air-quality readings are normal.</p>
      ) : (
        <div className="safety-alert-list">
          {visibleAlerts.map((alert) => {
            const event = events.find(
              (item) => item.alert.id === alert.id && item.resolvedAt === null,
            );
            return (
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
                {event && !event.acknowledged && (
                  <button
                    className="safety-acknowledge"
                    onClick={() => onAcknowledge(event.eventId)}
                    type="button"
                  >
                    Acknowledge
                  </button>
                )}
              </div>
            </article>
            );
          })}
        </div>
      )}
    </section>
  );
}
