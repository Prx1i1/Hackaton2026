import type { Appearance } from "../types";
import "./SettingsMenu.css";

type SettingsMenuProps = {
  appearance: Appearance;
  onAppearanceChange: (appearance: Appearance) => void;
  nativeThemeError: string;
};

export function SettingsMenu({
  appearance,
  onAppearanceChange,
  nativeThemeError,
}: SettingsMenuProps) {
  return (
    <details className="settings-menu">
      <summary aria-label="Settings" title="Appearance settings">
        <span aria-hidden="true">⚙</span>
      </summary>
      <div className="settings-panel">
        <p className="settings-title">Appearance</p>
        <fieldset>
          <legend className="visually-hidden">Choose appearance</legend>
          {(["light", "dark"] as const).map((theme) => (
            <label className="appearance-option" key={theme}>
              <input
                checked={appearance === theme}
                name="appearance"
                onChange={() => onAppearanceChange(theme)}
                type="radio"
                value={theme}
              />
              <span className={`appearance-swatch ${theme}-swatch`} />
              <span>{theme === "light" ? "Light mode" : "Dark mode"}</span>
            </label>
          ))}
        </fieldset>
        {nativeThemeError && (
          <p className="settings-error" role="status">
            {nativeThemeError}
          </p>
        )}
      </div>
    </details>
  );
}
