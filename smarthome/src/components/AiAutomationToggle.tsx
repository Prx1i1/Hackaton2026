import { useId } from "react";
import "./AiAutomationToggle.css";

type AiAutomationToggleProps = {
  enabled: boolean;
  pending: boolean;
  error: string;
  onChange: (enabled: boolean) => void;
  label?: string;
  note?: string;
};

export function AiAutomationToggle({
  enabled,
  pending,
  error,
  onChange,
  label = "AI control everywhere",
  note = "Learns always · temperature + lighting",
}: AiAutomationToggleProps) {
  const noteId = useId();

  return (
    <div
      className="ai-automation-control"
      title="Models learn from your settings and use time of day to control temperature and lighting."
    >
      <div className="ai-automation-copy">
        <span className="ai-automation-title">{label}</span>
        <span className="ai-automation-note" id={noteId}>
          {note}
        </span>
      </div>
      <button
        aria-checked={enabled}
        aria-label={label}
        aria-describedby={noteId}
        className={`ai-switch${enabled ? " is-enabled" : ""}`}
        disabled={pending}
        onClick={() => onChange(!enabled)}
        role="switch"
        title={
          enabled
            ? "Disable AI control. Learning continues either way."
            : "Enable AI control. Learning continues either way."
        }
        type="button"
      >
        <span>{enabled ? "On" : "Off"}</span>
      </button>
      {error && (
        <span className="ai-automation-error" role="status">
          {error}
        </span>
      )}
    </div>
  );
}
