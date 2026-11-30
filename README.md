# Light Box

Light Box is a lightweight Windows desktop browser for web games. It uses Tauri v2 and the system WebView2 (Chromium) runtime, so it stays small and starts fast.

## Download

The Windows installer is committed in `releases/`:

`https://github.com/pitsanubomb/Light-box/raw/main/releases/Light-Box_0.1.0_x64-setup.exe`

Verify the download with `releases/Light-Box_0.1.0_x64-setup.exe.sha256`. The file contains the SHA256 hash and the installer name. Use `certutil -hashfile Light-Box_0.1.0_x64-setup.exe SHA256` in PowerShell to compare.

## Requirements

- Windows with the WebView2 runtime installed
- Rust toolchain with the MSVC target
- Visual Studio Build Tools 2022 with the "Desktop development with C++" workload
- Node.js and npm

## Run

```powershell
npm install
npm run tauri dev
```

Build an installer:

```powershell
npm run tauri build
```

The installer is written to `src-tauri/target/release/bundle/nsis/`.

## Use

Type a game URL, or choose a preset, then press Play. Light Box navigates the single webview directly to the game. To return to the launcher, use Home.

Keyboard shortcuts:

- `Ctrl+L`: home
- `Alt+Left`: back
- `Ctrl+R`: reload
- `F11`: toggle fullscreen

The native menu at the top of the window provides the same actions, plus "Edit presets file" and "Clear game data".

## Presets

Presets live in `presets.json` inside the app config directory. The app creates the file with two example entries on first run. Use "Add preset" in the launcher, or edit the file in Notepad via "Edit presets file". After editing the file externally, reopen the launcher to reload presets.

## Performance notes

- One window and one webview are used during play.
- The frontend is plain HTML, CSS, and JavaScript with no framework.
- GPU acceleration stays enabled because games need WebGL.
- "Clear game data" removes stored browsing data from the webview.
- Release builds use size-focused Rust settings and strip debug symbols.
