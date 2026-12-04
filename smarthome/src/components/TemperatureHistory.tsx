import { useEffect, useState } from "react";
import { fetchTemperatureHistory } from "../api/homeApi";
import type { TemperatureSample } from "../types";

const MAX_CHART_POINTS = 240;
const HISTORY_REFRESH_MS = 60_000;

function chartSamples(samples: TemperatureSample[]) {
  if (samples.length <= MAX_CHART_POINTS) return samples;
  const interval = (samples.length - 1) / (MAX_CHART_POINTS - 1);
  return Array.from({ length: MAX_CHART_POINTS }, (_, index) =>
    samples[Math.round(index * interval)],
  );
}

export function TemperatureHistory({ roomId }: { roomId: string }) {
  const [samples, setSamples] = useState<TemperatureSample[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");

  useEffect(() => {
    let active = true;
    let requestInProgress = false;

    async function loadHistory() {
      if (requestInProgress) return;
      requestInProgress = true;
      try {
        const history = await fetchTemperatureHistory(roomId);
        if (active) {
          setSamples(history);
          setError("");
        }
      } catch (loadError) {
        if (active) {
          setError(
            loadError instanceof Error
              ? loadError.message
              : "Could not load temperature history.",
          );
        }
      } finally {
        requestInProgress = false;
        if (active) setLoading(false);
      }
    }

    setLoading(true);
    setError("");
    void loadHistory();
    const intervalId = window.setInterval(
      () => void loadHistory(),
      HISTORY_REFRESH_MS,
    );
    return () => {
      active = false;
      window.clearInterval(intervalId);
    };
  }, [roomId]);

  const points = chartSamples(samples);
  const values = points.map((sample) => sample.temperature);
  const minTemperature = values.length ? Math.min(...values) : 0;
  const maxTemperature = values.length ? Math.max(...values) : 1;
  const range = Math.max(maxTemperature - minTemperature, 1);
  const coordinates = points.map((sample, index) => {
    const x = points.length > 1 ? 36 + (568 * index) / (points.length - 1) : 320;
    const y = 16 + (maxTemperature - sample.temperature) * (138 / range);
    return { x, y };
  });

  return (
    <section className="temperature-history" aria-labelledby="temperature-history-title">
      <div className="temperature-history-heading">
        <div>
          <h3 id="temperature-history-title">Temperature history</h3>
          <p>Last 24 hours · recorded once a minute</p>
        </div>
        {samples.length > 0 && (
          <span className="history-current-reading">
            Latest {samples[samples.length - 1].temperature.toFixed(1)}°C
          </span>
        )}
      </div>

      {error && (
        <p className="history-message history-error" role="alert">
          Showing saved readings. Refresh failed: {error}
        </p>
      )}
      {loading && samples.length === 0 ? (
        <p className="history-message">Loading temperature history…</p>
      ) : samples.length === 0 && !error ? (
        <p className="history-message">
          Temperature history will appear after the first sensor reading.
        </p>
      ) : samples.length > 0 ? (
        <div className="temperature-chart">
          <span className="chart-max-label">{maxTemperature.toFixed(1)}°</span>
          <span className="chart-min-label">{minTemperature.toFixed(1)}°</span>
          <svg
            aria-label="Room temperature over the last 24 hours"
            className="temperature-chart-svg"
            preserveAspectRatio="none"
            role="img"
            viewBox="0 0 640 180"
          >
            <line x1="36" x2="604" y1="16" y2="16" />
            <line x1="36" x2="604" y1="85" y2="85" />
            <line x1="36" x2="604" y1="154" y2="154" />
            {coordinates.length > 1 && (
              <polyline
                points={coordinates
                  .map(({ x, y }) => `${x},${y}`)
                  .join(" ")}
              />
            )}
            {coordinates.length === 1 && (
              <circle cx={coordinates[0].x} cy={coordinates[0].y} r="4" />
            )}
          </svg>
          <div className="temperature-chart-time-labels">
            <span>24 hours ago</span>
            <span>Now</span>
          </div>
        </div>
      ) : null}
    </section>
  );
}
