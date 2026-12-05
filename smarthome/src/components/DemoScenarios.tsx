import { useState } from "react";
import type { DemoScenario } from "../types";
import "./DemoScenarios.css";

const SCENARIOS: Array<{ id: DemoScenario; label: string }> = [
  { id: "co2-spike", label: "CO₂ spike" },
  { id: "smoke-alarm", label: "Smoke alarm" },
  { id: "water-leak", label: "Water leak" },
  { id: "overheat", label: "Overheating room" },
  { id: "low-battery", label: "Low sensor battery" },
  { id: "sensor-offline", label: "Sensor offline" },
  { id: "heat-wave", label: "Heat wave" },
];

type DemoScenariosProps = {
  activeScenario: DemoScenario | null;
  pending: boolean;
  onChange: (scenario: DemoScenario | null) => Promise<void>;
};

export function DemoScenarios({
  activeScenario,
  pending,
  onChange,
}: DemoScenariosProps) {
  const [selectedScenario, setSelectedScenario] =
    useState<DemoScenario>("co2-spike");
  const [error, setError] = useState("");

  async function changeScenario(scenario: DemoScenario | null) {
    setError("");
    try {
      await onChange(scenario);
    } catch (changeError) {
      setError(
        changeError instanceof Error
          ? changeError.message
          : "Could not change the mock scenario.",
      );
    }
  }

  return (
    <section className="demo-scenarios" aria-labelledby="demo-scenarios-title">
      <div>
        <p className="eyebrow">MOCK HOUSE</p>
        <h2 id="demo-scenarios-title">Demo scenarios</h2>
        <p>
          Simulate alerts and environmental changes locally. These readings are
          not real sensor data.
        </p>
      </div>
      <div className="demo-scenario-controls">
        <label>
          <span className="visually-hidden">Choose a demo scenario</span>
          <select
            disabled={pending || activeScenario !== null}
            onChange={(event) => {
              const scenario = SCENARIOS.find(
                (item) => item.id === event.currentTarget.value,
              );
              if (scenario) setSelectedScenario(scenario.id);
            }}
            value={selectedScenario}
          >
            {SCENARIOS.map((scenario) => (
              <option key={scenario.id} value={scenario.id}>
                {scenario.label}
              </option>
            ))}
          </select>
        </label>
        {activeScenario ? (
          <button
            className="demo-stop-button"
            disabled={pending}
            onClick={() => void changeScenario(null)}
            type="button"
          >
            {pending ? "Resetting…" : "Reset scenario"}
          </button>
        ) : (
          <button
            className="demo-run-button"
            disabled={pending}
            onClick={() => void changeScenario(selectedScenario)}
            type="button"
          >
            {pending ? "Starting…" : "Run scenario"}
          </button>
        )}
      </div>
      {activeScenario && (
        <span className="demo-active-label">
          Active: {SCENARIOS.find((scenario) => scenario.id === activeScenario)?.label}
        </span>
      )}
      {error && <p className="demo-scenario-error" role="alert">{error}</p>}
    </section>
  );
}
