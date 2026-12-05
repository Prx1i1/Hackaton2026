import { Dialog } from "./Dialog";
import type { SafetyAlertEvent } from "../hooks/useSafetyMonitor";

type SafetyHistoryDialogProps = {
  events: SafetyAlertEvent[];
  onAcknowledge: (eventId: string) => void;
  onClose: () => void;
};

function formatTime(timestamp: number) {
  return new Date(timestamp).toLocaleString([], {
    dateStyle: "medium",
    timeStyle: "short",
  });
}

export function SafetyHistoryDialog({
  events,
  onAcknowledge,
  onClose,
}: SafetyHistoryDialogProps) {
  return (
    <Dialog
      onClose={onClose}
      panelClassName="safety-history-dialog"
      title="Safety alert history"
    >
      {events.length === 0 ? (
        <p className="safety-history-empty">No safety events have been recorded.</p>
      ) : (
        <div className="safety-history-list">
          {[...events].reverse().map((event) => (
            <article
              className={`safety-history-event is-${event.alert.severity}`}
              key={event.eventId}
            >
              <div>
                <strong>{event.alert.title}</strong>
                <p>
                  {event.alert.roomName} · {event.alert.deviceName}
                </p>
                <p>{event.alert.description}</p>
                <small>
                  Started {formatTime(event.firstSeenAt)}
                  {event.resolvedAt
                    ? ` · Resolved ${formatTime(event.resolvedAt)}`
                    : " · Active"}
                  {event.acknowledged ? " · Acknowledged" : ""}
                </small>
              </div>
              {!event.acknowledged && (
                <button
                  onClick={() => onAcknowledge(event.eventId)}
                  type="button"
                >
                  Acknowledge
                </button>
              )}
            </article>
          ))}
        </div>
      )}
    </Dialog>
  );
}
