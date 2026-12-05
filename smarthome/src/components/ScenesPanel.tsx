import { useState, type FormEvent } from "react";
import type { Scene, SceneSchedule } from "../types";
import "./ScenesPanel.css";

type ScenesPanelProps = {
  scenes: Scene[];
  localTime: string;
  pending: boolean;
  onCapture: (
    name: string,
    schedule: SceneSchedule | null,
  ) => Promise<unknown>;
  onActivate: (sceneId: string) => Promise<void>;
  onDelete: (sceneId: string) => Promise<void>;
};

const WEEKDAYS = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

function getErrorMessage(error: unknown) {
  if (error instanceof Error) return error.message;
  if (typeof error === "string") return error;
  return "Could not update scenes.";
}

export function ScenesPanel({
  scenes,
  localTime,
  pending,
  onCapture,
  onActivate,
  onDelete,
}: ScenesPanelProps) {
  const [name, setName] = useState("");
  const [scheduled, setScheduled] = useState(false);
  const [time, setTime] = useState(localTime);
  const [days, setDays] = useState([0, 1, 2, 3, 4, 5, 6]);
  const [error, setError] = useState("");
  const [actionPending, setActionPending] = useState("");

  async function captureScene(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const trimmedName = name.trim();
    if (!trimmedName) {
      setError("Enter a name for this scene.");
      return;
    }
    if (scheduled && days.length === 0) {
      setError("Choose at least one weekday for the schedule.");
      return;
    }

    setActionPending("capture");
    setError("");
    try {
      await onCapture(
        trimmedName,
        scheduled ? { time, days: [...days].sort() } : null,
      );
      setName("");
      setScheduled(false);
    } catch (captureError) {
      setError(getErrorMessage(captureError));
    } finally {
      setActionPending("");
    }
  }

  async function runAction(id: string, action: () => Promise<void>) {
    setActionPending(id);
    setError("");
    try {
      await action();
    } catch (actionError) {
      setError(getErrorMessage(actionError));
    } finally {
      setActionPending("");
    }
  }

  return (
    <section className="scenes-panel" aria-labelledby="scenes-heading">
      <div className="scenes-heading">
        <div>
          <p className="eyebrow">QUICK ROUTINES</p>
          <h2 id="scenes-heading">Scenes & schedules</h2>
          <p>Save the current device settings, then run them anytime or weekly.</p>
        </div>
      </div>

      <form className="scene-capture-form" onSubmit={captureScene}>
        <label>
          <span>Scene name</span>
          <input
            maxLength={80}
            onChange={(event) => setName(event.currentTarget.value)}
            placeholder="e.g. Good night"
            value={name}
          />
        </label>
        <label className="scene-schedule-toggle">
          <input
            checked={scheduled}
            onChange={(event) => setScheduled(event.currentTarget.checked)}
            type="checkbox"
          />
          Schedule weekly
        </label>
        {scheduled && (
          <div className="scene-schedule-fields">
            <label>
              <span>Run at</span>
              <input
                onChange={(event) => setTime(event.currentTarget.value)}
                type="time"
                value={time}
              />
            </label>
            <div className="scene-weekdays" aria-label="Schedule weekdays">
              {WEEKDAYS.map((day, index) => (
                <label key={day}>
                  <input
                    checked={days.includes(index)}
                      onChange={(event) => {
                        const checked = event.currentTarget.checked;
                        setDays((current) =>
                          checked
                            ? [...current, index]
                            : current.filter((value) => value !== index),
                        );
                      }}
                    type="checkbox"
                  />
                  {day}
                </label>
              ))}
            </div>
          </div>
        )}
        <button
          className="primary-button"
          disabled={pending || actionPending !== ""}
          type="submit"
        >
          {actionPending === "capture" ? "Saving…" : "Save current settings"}
        </button>
      </form>

      <p className="scene-note">
        Running a scene pauses AI control for affected categories in each room
        for one hour.
      </p>
      {error && <p className="scene-error" role="alert">{error}</p>}

      {scenes.length === 0 ? (
        <p className="scene-empty">No scenes saved yet.</p>
      ) : (
        <div className="scene-list">
          {scenes.map((scene) => (
            <article className="scene-card" key={scene.id}>
              <div>
                <strong>{scene.name}</strong>
                <span>
                  {scene.actions.length} device
                  {scene.actions.length === 1 ? "" : "s"}
                  {scene.schedule
                    ? ` · ${scene.schedule.time} · ${scene.schedule.days
                        .map((day) => WEEKDAYS[day])
                        .join(", ")}`
                    : " · Manual"}
                </span>
              </div>
              <div className="scene-actions">
                <button
                  disabled={pending || actionPending !== ""}
                  onClick={() =>
                    void runAction(scene.id, () => onActivate(scene.id))
                  }
                  type="button"
                >
                  {actionPending === scene.id ? "Running…" : "Run"}
                </button>
                <button
                  aria-label={`Delete ${scene.name} scene`}
                  className="scene-delete"
                  disabled={pending || actionPending !== ""}
                  onClick={() =>
                    void runAction(`delete:${scene.id}`, () =>
                      onDelete(scene.id),
                    )
                  }
                  type="button"
                >
                  Delete
                </button>
              </div>
            </article>
          ))}
        </div>
      )}
    </section>
  );
}
