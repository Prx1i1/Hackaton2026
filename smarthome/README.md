# Haven Smart Home

Haven is a Tauri + React smart home dashboard. It loads rooms and devices from a local Rust mock service, supports light and dark appearance, and opens a room dashboard when you select a room.

## Local mock home service

- Rust commands in `src-tauri/src/home.rs` provide a seeded home snapshot and add-device operation without network requests.
- Device controls in the mock support power, light level, thermostat targets, humidity targets, and blind position.
- The frontend refreshes the home snapshot every five seconds. Each refresh advances the mock temperature and humidity toward active device targets; a refresh error is shown while the last known data remains available.
- Room tiles show the current temperature and humidity before opening. The room editor can add, rename, delete, and reorder rooms; drag room headings to reorder, or drag devices between rooms and into the unassigned area. Deleting a room keeps its devices unassigned. Devices can also be added without a room.
- Open a room tile to adjust appliance controls. A device’s options menu can move it to another room or delete it.
- Seeded rooms include CO₂ sensors and smoke detectors; the kitchen also has a water-leak sensor. CO₂ alerts start at 1,000 ppm (critical at 1,500 ppm), high-temperature alerts at 35°C (critical at 45°C), and low-battery warnings below 15%. Smoke and leak detections are critical alerts.
- Room climate readings are sampled no more than once per minute and persisted in the Tauri app-data directory as `temperature_history.json`. The app retains seven days of samples and plots the last 24 hours of temperature and humidity in the room details view.
- AI auto-control applies learned temperature predictions when enabled. Each manual thermostat setpoint is saved as a high-weight training sample so future predictions favor the user’s choice; learning also continues while auto-control is off. Other device categories are controlled manually.
- The frontend calls the home, device, and room-management commands through Tauri `invoke`.
- Mock data and added devices live in memory and reset when the app restarts.
- The command payload and response types are kept compatible with the frontend `Room`, `Device`, and `NewDevice` types so the mock can later be replaced by a real service.

The settings menu persists the selected appearance. In the Tauri app, it also applies the theme to the native window.

## Development

- `npm run tauri dev` starts the Tauri app with its local Rust mock service.
- `npm run dev` starts only the browser frontend; Tauri commands are not available there.
- `npm run build` type-checks and builds the app.

## Recommended IDE Setup

- [VS Code](https://code.visualstudio.com/) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
