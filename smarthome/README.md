# Haven Smart Home

Haven is a Tauri + React smart home dashboard. It loads rooms and devices from the backend, supports light and dark appearance, lets you add devices, and opens a detail popup when you select one.

## Backend API

- `GET /api/rooms` returns an array of `{ id, name, icon?, deviceIds }` records.
- `GET /api/devices` returns an array of `{ id, name, type, roomId, status }` records.
- `POST /api/devices` accepts `{ name, type, roomId }` and returns the created device in the same shape as `GET /api/devices`.

The app requests these paths from the current origin by default. To use a backend hosted elsewhere, set `VITE_API_BASE_URL` to its origin (for example, `http://localhost:3000`) in the Vite environment before starting or building the app. The backend must allow cross-origin requests when its origin differs from the app.

The settings menu persists the selected appearance. In the Tauri app, it also applies the theme to the native window.

## Development

- `npm run dev` starts the Vite development server.
- `npm run build` type-checks and builds the app.

## Recommended IDE Setup

- [VS Code](https://code.visualstudio.com/) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
