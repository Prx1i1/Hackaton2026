# Haven Smart Home

Haven is a Tauri + React smart home dashboard. It loads rooms and devices from a local Rust mock service, supports light and dark appearance, lets you add devices, and opens a room dashboard when you select a room.

## Local mock home service

- Rust commands in `src-tauri/src/home.rs` provide a seeded home snapshot and add-device operation without network requests.
- Device controls in the mock support power, light level, thermostat targets, humidity targets, and blind position.
- The frontend refreshes the home snapshot every five seconds. Each refresh advances the mock temperature and humidity toward active device targets; a refresh error is shown while the last known data remains available.
- Open a room tile to see its climate readings and appliances, adjust device controls, and move devices between rooms.
- AI auto-control applies the existing learned temperature predictions when enabled. Manual thermostat setpoints continue training the model when auto-control is off. Other device categories are currently controlled manually.
- The frontend calls `get_home_snapshot`, `add_device`, `set_device_settings`, and `set_ai_automation` through Tauri `invoke`.
- Mock data and added devices live in memory and reset when the app restarts.
- The command payload and response types are kept compatible with the frontend `Room`, `Device`, and `NewDevice` types so the mock can later be replaced by a real service.

The settings menu persists the selected appearance. In the Tauri app, it also applies the theme to the native window.

## Development

- `npm run tauri dev` starts the Tauri app with its local Rust mock service.
- `npm run dev` starts only the browser frontend; Tauri commands are not available there.
- `npm run build` type-checks and builds the app.

## Recommended IDE Setup

- [VS Code](https://code.visualstudio.com/) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
