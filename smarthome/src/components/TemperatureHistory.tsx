import { useEffect, useState } from "react";
import { fetchTemperatureHistory } from "../api/homeApi";
import type { TemperatureSample } from "../types";

const MAX_CHART_POINTS = 240;
const HISTORY_REFRESH_MS = 60_000;
const HISTORY_RANGES = [6, 24, 168] as const;

function chartSamples(samples: TemperatureSample[]) {
  if (samples.length <= MAX_CHART_POINTS) return samples;
  const interval = (samples.length - 1) / (MAX_CHART_POINTS - 1);
  return Array.from({ length: MAX_CHART_POINTS }, (_, index) =>
    samples[Math.round(index * interval)],
  );
}

export function TemperatureHistory({
  roomId,
  energyPricePerKwh,
}: {
  roomId: string;
  energyPricePerKwh: number;
}) {
  const [samples, setSamples] = useState<TemperatureSample[]>([]);
  const [hours, setHours] = useState<(typeof HISTORY_RANGES)[number]>(24);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");

  useEffect(() => {
    let active = true;
    let requestInProgress = false;

    async function loadHistory() {
      if (requestInProgress) return;
      requestInProgress = true;
      try {
        const history = await fetchTemperatureHistory(roomId, hours);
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
  }, [hours, roomId]);

  const points = chartSamples(samples);
  const values = points.flatMap((sample) =>
    sample.targetTemperature === undefined
      ? [sample.temperature]
      : [sample.temperature, sample.targetTemperature],
  );
  const minTemperature = values.length ? Math.min(...values) : 0;
  const maxTemperature = values.length ? Math.max(...values) : 1;
  const range = Math.max(maxTemperature - minTemperature, 1);
  const coordinates = points.map((sample, index) => {
    const x = points.length > 1 ? 36 + (568 * index) / (points.length - 1) : 320;
    const y = 16 + (maxTemperature - sample.temperature) * (138 / range);
    return { x, y };
  });
  const targetCoordinates = points.flatMap((sample, index) => {
    if (sample.targetTemperature === undefined) return [];
    const x = points.length > 1 ? 36 + (568 * index) / (points.length - 1) : 320;
    const y =
      16 + (maxTemperature - sample.targetTemperature) * (138 / range);
    return [{ x, y }];
  });
  const targetChangeMarkers = samples.flatMap((sample) => {
    if (
      sample.targetChangeSource === undefined ||
      sample.targetTemperature === undefined
    ) {
      return [];
    }
    const firstRecordedAt = samples[0]?.recordedAt ?? sample.recordedAt;
    const lastRecordedAt = samples[samples.length - 1]?.recordedAt ?? sample.recordedAt;
    const elapsed = lastRecordedAt - firstRecordedAt;
    const x =
      elapsed > 0
        ? 36 + (568 * (sample.recordedAt - firstRecordedAt)) / elapsed
        : 320;
    const y = 16 + (maxTemperature - sample.targetTemperature) * (138 / range);
    return [{ x, y, source: sample.targetChangeSource, target: sample.targetTemperature }];
  });
  const humidityCoordinates = points.map((sample, index) => {
    const x = points.length > 1 ? 36 + (568 * index) / (points.length - 1) : 320;
    return { x, y: 16 + (100 - sample.humidity) * 1.38 };
  });
  const energyWh = samples.reduce(
    (total, sample) => total + sample.estimatedEnergyWh,
    0,
  );
  const energyKwh = energyWh / 1_000;
  const latestPower = samples[samples.length - 1]?.estimatedPowerWatts ?? 0;
  const powerMaximum = Math.max(
    1,
    ...points.map((sample) => sample.estimatedPowerWatts),
  );
  const powerCoordinates = points.map((sample, index) => {
    const x = points.length > 1 ? 36 + (568 * index) / (points.length - 1) : 320;
    const y = 16 + (powerMaximum - sample.estimatedPowerWatts) * 138 / powerMaximum;
    return { x, y };
  });

  return (
    <section className="temperature-history" aria-labelledby="temperature-history-title">
      <div className="temperature-history-heading">
        <div>
          <h3 id="temperature-history-title">Climate &amp; energy history</h3>
          <p>Recorded once a minute</p>
        </div>
        {samples.length > 0 && (
          <span className="history-current-reading">
            Latest {samples[samples.length - 1].temperature.toFixed(1)}°C
          </span>
        )}
      </div>
      <div className="history-range-picker" aria-label="History time range">
        {HISTORY_RANGES.map((rangeHours) => (
          <button
            aria-pressed={hours === rangeHours}
            key={rangeHours}
            onClick={() => setHours(rangeHours)}
            type="button"
          >
            {rangeHours === 168 ? "7 days" : `${rangeHours} hours`}
          </button>
        ))}
      </div>

      {error && (
        <p className="history-message history-error" role="alert">
          Showing saved readings. Refresh failed: {error}
        </p>
      )}
      {samples.length > 0 && (
        <div className="energy-summary">
          <span>
            <strong>{energyKwh.toFixed(2)} kWh</strong>
            <small>Estimated use · {hours === 168 ? "7d" : `${hours}h`}</small>
          </span>
          <span>
            <strong>{latestPower.toFixed(0)} W</strong>
            <small>Estimated current load</small>
          </span>
          <span>
            <strong>{(energyKwh * energyPricePerKwh).toFixed(2)}</strong>
            <small>Estimated cost · {hours === 168 ? "7d" : `${hours}h`}</small>
          </span>
        </div>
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
            aria-label={`Room temperature and thermostat target over ${hours === 168 ? "the last 7 days" : `the last ${hours} hours`}`}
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
                className="temperature-line"
                points={coordinates
                  .map(({ x, y }) => `${x},${y}`)
                  .join(" ")}
              />
            )}
            {targetCoordinates.length > 1 && (
              <polyline
                className="temperature-target-line"
                points={targetCoordinates
                  .map(({ x, y }) => `${x},${y}`)
                  .join(" ")}
              />
            )}
            {targetChangeMarkers.map((marker, index) => (
              <circle
                className={`target-change-marker target-change-${marker.source}`}
                cx={marker.x}
                cy={marker.y}
                key={`${marker.source}-${index}`}
                r="4"
              >
                <title>
                  {`${marker.source} setpoint change · ${marker.target.toFixed(1)}°C`}
                </title>
              </circle>
            ))}
            {coordinates.length === 1 && (
              <circle cx={coordinates[0].x} cy={coordinates[0].y} r="4" />
            )}
          </svg>
          <div className="temperature-chart-time-labels">
            <span>{hours === 168 ? "7 days ago" : `${hours} hours ago`}</span>
            <span>Now</span>
          </div>
          <p className="history-legend">
            Solid: room temperature · dashed: thermostat target
          </p>
          <div className="target-change-legend" aria-label="Setpoint change sources">
            <span><i className="target-change-marker target-change-manual" />Manual</span>
            <span><i className="target-change-marker target-change-AI" />AI</span>
            <span><i className="target-change-marker target-change-scene" />Scene</span>
          </div>
          <div className="humidity-chart">
            <strong>Humidity</strong>
            <div className="humidity-chart-plot">
              <span className="chart-max-label">100%</span>
              <span className="chart-min-label">0%</span>
              <svg
                aria-label={`Room humidity over ${hours === 168 ? "the last 7 days" : `the last ${hours} hours`}`}
                className="temperature-chart-svg"
                preserveAspectRatio="none"
                role="img"
                viewBox="0 0 640 180"
              >
                <line x1="36" x2="604" y1="16" y2="16" />
                <line x1="36" x2="604" y1="85" y2="85" />
                <line x1="36" x2="604" y1="154" y2="154" />
                {humidityCoordinates.length > 1 && (
                  <polyline
                    className="humidity-line"
                    points={humidityCoordinates
                      .map(({ x, y }) => `${x},${y}`)
                      .join(" ")}
                  />
                )}
              </svg>
            </div>
            <div className="temperature-chart-time-labels">
              <span>{hours === 168 ? "7 days ago" : `${hours} hours ago`}</span>
              <span>Now</span>
            </div>
          </div>
          <div className="energy-chart">
            <strong>Estimated electrical load</strong>
            <svg
              aria-label={`Estimated electrical load over ${hours === 168 ? "the last 7 days" : `the last ${hours} hours`}`}
              className="temperature-chart-svg"
              preserveAspectRatio="none"
              role="img"
              viewBox="0 0 640 180"
            >
              <line x1="36" x2="604" y1="16" y2="16" />
              <line x1="36" x2="604" y1="85" y2="85" />
              <line x1="36" x2="604" y1="154" y2="154" />
              {powerCoordinates.length > 1 && (
                <polyline
                  className="estimated-load-line"
                  points={powerCoordinates
                    .map(({ x, y }) => `${x},${y}`)
                    .join(" ")}
                />
              )}
            </svg>
          </div>
        </div>
      ) : null}
    </section>
  );
}
