import { useEffect, useState, type FormEvent } from "react";
import type { Appearance } from "../types";
import { AiAutomationToggle } from "./AiAutomationToggle";
import "./SettingsMenu.css";

type SettingsMenuProps = {
  appearance: Appearance;
  onAppearanceChange: (appearance: Appearance) => void;
  nativeThemeError: string;
  localTime: string;
  timeOverride: string | null;
  timePending: boolean;
  timeError: string;
  onTimeOverride: (time: string | null) => Promise<void>;
  aiPending: boolean;
  aiError: string;
  allAiEnabled: boolean;
  onChangeAllAi: (enabled: boolean) => void;
  onEnableHeatingEverywhere: () => Promise<void>;
  onEnableAllTypesEverywhere: () => Promise<void>;
};

export function SettingsMenu({
  appearance,
  onAppearanceChange,
  nativeThemeError,
  localTime,
  timeOverride,
  timePending,
  timeError,
  onTimeOverride,
  aiPending,
  aiError,
  allAiEnabled,
  onChangeAllAi,
  onEnableHeatingEverywhere,
  onEnableAllTypesEverywhere,
}: SettingsMenuProps) {
  const [draftTime, setDraftTime] = useState(timeOverride ?? localTime);
  const [editingTime, setEditingTime] = useState(false);

  useEffect(() => {
    if (!editingTime) setDraftTime(timeOverride ?? localTime);
  }, [editingTime, localTime, timeOverride]);

  async function submitTime(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    await onTimeOverride(draftTime);
    setEditingTime(false);
  }

  return (
    <details className="settings-menu">
      <summary aria-label="Settings" title="Appearance settings">
        <span aria-hidden="true">⚙</span>
      </summary>
      <div className="settings-panel">
        <p className="settings-title">AI controls</p>
        <AiAutomationToggle
          enabled={allAiEnabled}
          error=""
          label="All AI everywhere"
          note="Heating + lighting · every room"
          onChange={onChangeAllAi}
          pending={aiPending}
        />
        <div className="ai-bulk-actions">
          <button
            disabled={aiPending}
            onClick={() => void onEnableHeatingEverywhere()}
            type="button"
          >
            Enable AI in all rooms
          </button>
          <button
            disabled={aiPending}
            onClick={() => void onEnableAllTypesEverywhere()}
            type="button"
          >
            Enable all AI types in all rooms
          </button>
        </div>
        {aiError && (
          <p className="settings-error" role="alert">
            {aiError}
          </p>
        )}
        <p className="settings-title appearance-settings-title">Appearance</p>
        <div className="appearance-toggle-row">
          <span>{appearance === "dark" ? "Dark mode" : "Light mode"}</span>
          <button
            aria-checked={appearance === "dark"}
            aria-label="Toggle dark mode"
            className={`appearance-toggle${appearance === "dark" ? " is-dark" : ""}`}
            onClick={() =>
              onAppearanceChange(appearance === "dark" ? "light" : "dark")
            }
            role="switch"
            type="button"
          >
            <span />
          </button>
        </div>
        <form className="app-time-form" onSubmit={submitTime}>
          <label htmlFor="app-clock-time">
            App time
            <input
              id="app-clock-time"
              onChange={(event) => {
                setDraftTime(event.currentTarget.value);
                setEditingTime(true);
              }}
              type="time"
              value={draftTime}
            />
          </label>
          <button className="app-time-apply" disabled={timePending} type="submit">
            {timePending ? "Applying…" : "Apply time"}
          </button>
          <button
            className="app-time-reset"
            disabled={timePending || timeOverride === null}
            onClick={() => {
              setEditingTime(false);
              setDraftTime(localTime);
              void onTimeOverride(null);
            }}
            type="button"
          >
            Use real local time ({localTime})
          </button>
          {timeError && (
            <p className="settings-error" role="alert">
              {timeError}
            </p>
          )}
        </form>
        {nativeThemeError && (
          <p className="settings-error" role="status">
            {nativeThemeError}
          </p>
        )}
      </div>
    </details>
  );
}
