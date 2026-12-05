import { useEffect, useRef, useState, type FormEvent } from "react";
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
  energyPricePerKwh: number;
  onEnergyPriceChange: (pricePerKwh: number) => Promise<void>;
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
  energyPricePerKwh,
  onEnergyPriceChange,
}: SettingsMenuProps) {
  const menuRef = useRef<HTMLDetailsElement>(null);
  const [draftTime, setDraftTime] = useState(timeOverride ?? localTime);
  const [editingTime, setEditingTime] = useState(false);
  const [energyPriceDraft, setEnergyPriceDraft] = useState(
    energyPricePerKwh.toFixed(2),
  );
  const [energyPriceError, setEnergyPriceError] = useState("");
  const [energyPricePending, setEnergyPricePending] = useState(false);

  useEffect(() => {
    if (!editingTime) setDraftTime(timeOverride ?? localTime);
  }, [editingTime, localTime, timeOverride]);

  useEffect(() => {
    setEnergyPriceDraft(energyPricePerKwh.toFixed(2));
  }, [energyPricePerKwh]);

  useEffect(() => {
    function closeOnOutsidePointer(event: PointerEvent) {
      const menu = menuRef.current;
      if (menu?.open && event.target instanceof Node && !menu.contains(event.target)) {
        menu.open = false;
      }
    }

    function closeOnEscape(event: KeyboardEvent) {
      const menu = menuRef.current;
      if (event.key === "Escape" && menu?.open) {
        menu.open = false;
        menu.querySelector("summary")?.focus();
      }
    }

    document.addEventListener("pointerdown", closeOnOutsidePointer);
    document.addEventListener("keydown", closeOnEscape);
    return () => {
      document.removeEventListener("pointerdown", closeOnOutsidePointer);
      document.removeEventListener("keydown", closeOnEscape);
    };
  }, []);

  async function submitTime(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    await onTimeOverride(draftTime);
    setEditingTime(false);
  }

  async function submitEnergyPrice(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const price = Number(energyPriceDraft);
    if (!Number.isFinite(price) || price < 0 || price > 1000) {
      setEnergyPriceError("Enter a price between 0 and 1000 per kWh.");
      return;
    }
    setEnergyPricePending(true);
    setEnergyPriceError("");
    try {
      await onEnergyPriceChange(price);
    } catch (error) {
      setEnergyPriceError(
        error instanceof Error ? error.message : "Could not save energy price.",
      );
    } finally {
      setEnergyPricePending(false);
    }
  }

  return (
    <details className="settings-menu" ref={menuRef}>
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
        <form className="energy-price-form" onSubmit={submitEnergyPrice}>
          <label htmlFor="energy-price">
            Energy price / kWh
            <input
              id="energy-price"
              max="1000"
              min="0"
              onChange={(event) => setEnergyPriceDraft(event.currentTarget.value)}
              step="0.01"
              type="number"
              value={energyPriceDraft}
            />
          </label>
          <button disabled={energyPricePending} type="submit">
            {energyPricePending ? "Saving…" : "Save price"}
          </button>
          {energyPriceError && (
            <p className="settings-error" role="alert">
              {energyPriceError}
            </p>
          )}
        </form>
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
