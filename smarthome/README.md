# Haven Smart Home

Haven is a Tauri + React smart home dashboard. It loads rooms and devices from a local Rust mock service, supports light and dark appearance, and opens a room dashboard when you select a room.

## Local mock home service

- Rust commands in `src-tauri/src/home.rs` provide a seeded home snapshot and add-device operation without network requests.
- Device controls in the mock support power, light level, thermostat targets, humidity targets, and blind position.
- The frontend refreshes the home snapshot every five seconds. Simulated outdoor temperature follows a day/night curve, peaks near 25°C at noon, and varies each day. Indoor temperatures respond to outdoor heat exchange while powered thermostats work toward their setpoints; humidity simulation continues separately.
- Room tiles show the current temperature and humidity before opening. The room editor can add, rename, delete, and reorder rooms; drag room headings to reorder, or drag devices between rooms and into the unassigned area. Deleting a room keeps its devices unassigned. Devices can also be added without a room.
- Open a room tile to adjust appliance controls. A device’s options menu can move it to another room or delete it.
- Seeded rooms include CO₂ sensors and smoke detectors; the kitchen also has a water-leak sensor. CO₂ alerts start at 1,000 ppm (critical at 1,500 ppm), high-temperature alerts at 35°C (critical at 45°C), and low-battery warnings below 15%. Smoke and leak detections are critical alerts.
- Room climate readings are sampled no more than once per minute and persisted in the Tauri app-data directory as `temperature_history.json`. The app retains seven days of samples and plots temperature, humidity, thermostat setpoint changes, and estimated electrical load over selectable 6-hour, 24-hour, and 7-day ranges. Setpoint markers distinguish manual, AI, and scene changes. Energy use and cost are estimates, not measured consumption; the energy price is configurable in Settings. The simulated outdoor temperature is shown in the home overview.
- Each room has separate heating-preference-AI and lighting-AI switches. The dashboard switch controls both categories everywhere; Settings also offers heating-only and all-categories bulk enable actions. A manual thermostat change records a high-weight preference sample and switches that room to the user’s saved preference; the thermostat controller remains active. Manual light level/color changes similarly disable only lighting AI there.
- Heating uses a per-room preference model and one shared thermostat controller. The preference model learns the user’s desired temperature by time and humidity from high-weight manual changes, and its AI switch selects between learned preferences and the saved manual preference. The shared thermostat controller always runs for powered thermostats, learning the bounded control setting needed to reach a preference from indoor/outdoor temperature, humidity, time, and observed error across all rooms. Controller samples are updated minutely and commands stay within the thermostat’s 16–30°C range. Preference data is stored in `room_training_data.json` and shared controller data in `thermostat_controller_data.json`; existing per-room controller samples are merged when loaded. A separate per-room lighting model uses time only to predict 0–100% brightness and light color.
- By default, the app clock follows the computer’s local time. Settings can temporarily override it to any time of day to try different model behavior.
- The frontend calls the home, device, and room-management commands through Tauri `invoke`.
- Rooms, devices, AI settings, scenes, AI holds, and energy price are saved as versioned configuration in the Tauri app-data directory. Learned temperature-preference, thermostat-controller, lighting samples, and climate history are stored separately there.
- Scenes capture current device settings and can be activated manually or on selected weekdays and times. Activating a scene temporarily holds AI control for the affected room categories.
- Safety alerts can be acknowledged and reviewed in local alert history. Stale sensors are detected, alert thresholds use hysteresis, and desktop notifications are opt-in. Alert history is stored in the WebView's local storage.
- Demo scenarios overlay mock sensor readings to exercise CO₂, smoke, leak, overheat, low-battery, offline-sensor, and heat-wave alerts. Clearing a scenario restores normal readings without overwriting saved device state.
- The command payload and response types are kept compatible with the frontend `Room`, `Device`, and `NewDevice` types so the mock can later be replaced by a real service.

The settings menu persists the selected appearance. In the Tauri app, it also applies the theme to the native window.

## Development

- `npm run tauri dev` starts the Tauri app with its local Rust mock service.
- `npm run dev` starts only the browser frontend; Tauri commands are not available there.
- `npm run build` type-checks and builds the app.

## Recommended IDE Setup

- [VS Code](https://code.visualstudio.com/) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
