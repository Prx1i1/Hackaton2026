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
        {nativeThemeError && (
          <p className="settings-error" role="status">
            {nativeThemeError}
          </p>
        )}
      </div>
    </details>
  );
}
