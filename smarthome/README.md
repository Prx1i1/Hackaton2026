# Haven Smart Home

Haven is a Tauri + React smart home dashboard. It loads rooms and devices from a local Rust mock service, supports light and dark appearance, lets you add devices, and opens a detail popup when you select one.

## Local mock home service

- Rust commands in `src-tauri/src/home.rs` provide a seeded home snapshot and add-device operation without network requests.
- The frontend calls `get_home_snapshot` and `add_device` through Tauri `invoke`.
- Mock data and added devices live in memory and reset when the app restarts.
- The command payload and response types are kept compatible with the frontend `Room`, `Device`, and `NewDevice` types so the mock can later be replaced by a real service.

The settings menu persists the selected appearance. In the Tauri app, it also applies the theme to the native window.

## Development

- `npm run tauri dev` starts the Tauri app with its local Rust mock service.
- `npm run dev` starts only the browser frontend; Tauri commands are not available there.
- `npm run build` type-checks and builds the app.

## Recommended IDE Setup

- [VS Code](https://code.visualstudio.com/) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
