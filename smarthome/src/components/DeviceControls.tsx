import { useEffect, useState, type FormEvent } from "react";
import type { Device, DeviceSettingsUpdate } from "../types";

type DeviceControlsProps = {
  device: Device;
  onSave: (deviceId: string, updates: DeviceSettingsUpdate) => Promise<void>;
};

type SliderProps = {
  label: string;
  value: number;
  min: number;
  max: number;
  step: number;
  formatValue: (value: number) => string;
  onChange: (value: number) => void;
  disabled: boolean;
  currentMarker?: number;
};

function SettingSlider({
  label,
  value,
  min,
  max,
  step,
  formatValue,
  onChange,
  disabled,
  currentMarker,
}: SliderProps) {
  const markerPosition =
    currentMarker === undefined
      ? undefined
      : ((Math.min(max, Math.max(min, currentMarker)) - min) / (max - min)) *
        100;
  const markerLabel =
    currentMarker === undefined ? undefined : formatValue(currentMarker);

  return (
    <label
      className={`setting-slider${currentMarker === undefined ? "" : " has-current-marker"}`}
    >
      <span className="setting-slider-heading">
        <span>{label}</span>
        <strong>{formatValue(value)}</strong>
      </span>
      <span
        className={`setting-slider-track${currentMarker === undefined ? "" : " has-current-marker"}`}
      >
        <input
          max={max}
          min={min}
          onChange={(event) => onChange(Number(event.currentTarget.value))}
          step={step}
          type="range"
          value={value}
          disabled={disabled}
        />
        {markerPosition !== undefined && markerLabel !== undefined && (
          <span
            aria-label={`Current thermostat setpoint: ${markerLabel}`}
            className="setting-slider-current-marker"
            style={{ left: `${markerPosition}%` }}
            title={`Current thermostat setpoint: ${markerLabel}`}
          />
        )}
      </span>
      <span className="setting-slider-range">
        <span>{formatValue(min)}</span>
        <span>{formatValue(max)}</span>
      </span>
      {markerLabel !== undefined && (
        <span className="setting-slider-marker-caption">
          Red marker: current thermostat setpoint {markerLabel}
        </span>
      )}
    </label>
  );
}

function getErrorMessage(error: unknown) {
  if (error instanceof Error) return error.message;
  if (typeof error === "string") return error;
  return "Could not update this device.";
}

export function DeviceControls({ device, onSave }: DeviceControlsProps) {
  const [draft, setDraft] = useState<DeviceSettingsUpdate>(() => ({
    power: device.settings.power,
    brightness: device.settings.brightness,
    color: device.settings.color,
    targetTemperature: device.settings.targetTemperature,
    targetHumidity: device.settings.targetHumidity,
    position: device.settings.position,
  }));
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState("");

  useEffect(() => {
    setDraft((current) => {
      const hasUnsavedChanges =
        current.brightness !== device.settings.brightness ||
        current.color !== device.settings.color ||
        current.targetTemperature !== device.settings.targetTemperature ||
        current.targetHumidity !== device.settings.targetHumidity ||
        current.position !== device.settings.position;
      if (hasUnsavedChanges) return current;

      return {
        power: device.settings.power,
        brightness: device.settings.brightness,
        color: device.settings.color,
        targetTemperature: device.settings.targetTemperature,
        targetHumidity: device.settings.targetHumidity,
        position: device.settings.position,
      };
    });
  }, [
    device.id,
    device.settings.power,
    device.settings.brightness,
    device.settings.color,
    device.settings.targetTemperature,
    device.settings.targetHumidity,
    device.settings.position,
  ]);

  const settings = device.settings;
  const isDirty =
    draft.brightness !== settings.brightness ||
    draft.color !== settings.color ||
    draft.targetTemperature !== settings.targetTemperature ||
    draft.targetHumidity !== settings.targetHumidity ||
    draft.position !== settings.position;

  async function saveSettings(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const updates: DeviceSettingsUpdate = {};
    if (draft.brightness !== settings.brightness && draft.brightness !== undefined) {
      updates.brightness = draft.brightness;
    }
    if (draft.color !== settings.color && draft.color !== undefined) {
      updates.color = draft.color;
    }
    if (
      draft.targetTemperature !== settings.targetTemperature &&
      draft.targetTemperature !== undefined
    ) {
      updates.targetTemperature = draft.targetTemperature;
    }
    if (
      draft.targetHumidity !== settings.targetHumidity &&
      draft.targetHumidity !== undefined
    ) {
      updates.targetHumidity = draft.targetHumidity;
    }
    if (draft.position !== settings.position && draft.position !== undefined) {
      updates.position = draft.position;
    }
    if (Object.keys(updates).length === 0) return;

    setSaving(true);
    setError("");
    try {
      await onSave(device.id, updates);
    } catch (saveError) {
      setError(getErrorMessage(saveError));
    } finally {
      setSaving(false);
    }
  }

  async function togglePower() {
    if (settings.power === undefined) return;

    setSaving(true);
    setError("");
    try {
      await onSave(device.id, { power: !settings.power });
    } catch (saveError) {
      setError(getErrorMessage(saveError));
    } finally {
      setSaving(false);
    }
  }

  const setDraftValue = (
    key: keyof DeviceSettingsUpdate,
    value: number | string,
  ) => {
    setDraft((current) => ({ ...current, [key]: value }));
  };

  const hasControls =
    settings.power !== undefined ||
    settings.brightness !== undefined ||
    settings.color !== undefined ||
    settings.targetTemperature !== undefined ||
    settings.targetHumidity !== undefined ||
    settings.position !== undefined;

  if (!hasControls) return null;

  return (
    <form className="device-controls" onSubmit={saveSettings}>
      <p className="device-controls-heading">Controls</p>
      {settings.power !== undefined && settings.brightness === undefined && (
        <div className="power-control">
          <div>
            <strong>Power</strong>
            <span>{settings.power ? "Device is on" : "Device is off"}</span>
          </div>
          <button
            aria-pressed={settings.power}
            className={`power-toggle${settings.power ? " is-on" : ""}`}
            disabled={saving}
            onClick={togglePower}
            type="button"
          >
            Turn {settings.power ? "off" : "on"}
          </button>
        </div>
      )}
      {settings.brightness !== undefined && (
        <SettingSlider
          formatValue={(value) => `${value}%`}
          label="Light level"
          max={100}
          min={0}
          onChange={(value) => setDraftValue("brightness", value)}
          step={1}
          disabled={saving}
          value={draft.brightness ?? settings.brightness}
        />
      )}
      {settings.color !== undefined && (
        <label className="setting-color">
          <span>Light color</span>
          <input
            aria-label="Light color"
            disabled={saving}
            onChange={(event) =>
              setDraftValue("color", event.currentTarget.value.toUpperCase())
            }
            type="color"
            value={draft.color ?? settings.color}
          />
          <strong>{draft.color ?? settings.color}</strong>
        </label>
      )}
      {settings.targetTemperature !== undefined && (
        <>
          {settings.currentTemperature !== undefined && (
            <p className="current-reading">
              Current room temperature: {settings.currentTemperature.toFixed(1)}°C
            </p>
          )}
          {settings.currentHumidity !== undefined && (
            <p className="current-reading">
              Current humidity: {settings.currentHumidity}%
            </p>
          )}
          <SettingSlider
            formatValue={(value) => `${value.toFixed(1)}°C`}
            label="Target temperature"
            max={30}
            min={16}
            onChange={(value) => setDraftValue("targetTemperature", value)}
            step={0.5}
            disabled={saving}
            value={draft.targetTemperature ?? settings.targetTemperature}
            currentMarker={settings.targetTemperature}
          />
        </>
      )}
      {settings.targetHumidity !== undefined && (
        <SettingSlider
          formatValue={(value) => `${value}%`}
          label="Target humidity"
          max={70}
          min={30}
          onChange={(value) => setDraftValue("targetHumidity", value)}
          step={1}
          disabled={saving}
          value={draft.targetHumidity ?? settings.targetHumidity}
        />
      )}
      {settings.position !== undefined && (
        <SettingSlider
          formatValue={(value) => `${value}%`}
          label="Blinds position"
          max={100}
          min={0}
          onChange={(value) => setDraftValue("position", value)}
          step={1}
          disabled={saving}
          value={draft.position ?? settings.position}
        />
      )}
      {error && (
        <p className="device-control-error" role="alert">
          {error}
        </p>
      )}
      {isDirty && (
        <button className="primary-button device-save-button" disabled={saving} type="submit">
          {saving ? "Saving…" : "Apply settings"}
        </button>
      )}
    </form>
  );
}
