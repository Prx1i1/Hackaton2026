import "./AiAutomationToggle.css";

type AiAutomationToggleProps = {
  enabled: boolean;
  pending: boolean;
  error: string;
  onChange: (enabled: boolean) => void;
};

export function AiAutomationToggle({
  enabled,
  pending,
  error,
  onChange,
}: AiAutomationToggleProps) {
  return (
    <div
      className="ai-automation-control"
      title="The current model auto-adjusts thermostat targets. Manual setpoints keep training it while auto-control is off."
    >
      <div className="ai-automation-copy">
        <span className="ai-automation-title">AI auto-control</span>
        <span className="ai-automation-note" id="ai-automation-note">
          Learns always · thermostat demo
        </span>
      </div>
      <button
        aria-checked={enabled}
        aria-label="AI automatic control"
        aria-describedby="ai-automation-note"
        className={`ai-switch${enabled ? " is-enabled" : ""}`}
        disabled={pending}
        onClick={() => onChange(!enabled)}
        role="switch"
        title={
          enabled
            ? "Disable automatic temperature suggestions. Learning continues either way."
            : "Enable AI temperature suggestions. Learning continues either way."
        }
        type="button"
      >
        <span />
      </button>
      {error && (
        <span className="ai-automation-error" role="status">
          {error}
        </span>
      )}
    </div>
  );
}
