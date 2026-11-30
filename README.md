# Light Box

Light Box is a lightweight Windows browser for web games. It uses Tauri v2 and the system WebView2 (Chromium) runtime. It opens one window, starts fast, and uses little memory.

## Download

Download the Windows installer from this repository:

`https://github.com/pitsanubomb/Light-box/raw/main/releases/Light-Box_0.1.6_x64-setup.exe`

The file is about 1 MB. WebView2 is already present on most Windows systems. If it is missing, the installer downloads it.

Verify the file with the checksum in `releases/Light-Box_0.1.6_x64-setup.exe.sha256`:

```powershell
certutil -hashfile Light-Box_0.1.6_x64-setup.exe SHA256
```

Compare the output with the hash in the `.sha256` file.

## How to install

1. Download `Light-Box_0.1.6_x64-setup.exe`.
2. Double-click the file.
3. Follow the installer prompts.
4. Open Light Box from the Start menu.

## How to use

1. Type a game address in the URL field, for example `poki.com`, then press Play.
2. Or choose one of the preset buttons.
3. The launcher closes and the game opens in the same window.
4. Press `Ctrl+L` to return to the launcher.

Keyboard shortcuts:

- `Ctrl+L` — home (launcher)
- `Alt+Left` — back
- `Ctrl+R` — reload
- `F11` — toggle fullscreen

The menu at the top of the window also has Home, Back, Reload, Fullscreen, Edit presets file, and Clear game data.

### Fullscreen on play

The launcher has a "Fullscreen on play" checkbox. It is on by default. Turn it off if you want the game to open in a normal window.

### Presets

Presets are stored in `presets.json` in the app config directory. The app creates the file with two examples on first run. Use "Add preset" in the launcher, or click "Edit presets file" to edit it in Notepad. After editing the file outside the app, return to the launcher with `Ctrl+L` to load the changes.

### Clear game data

Click "Clear game data" to remove stored browsing data from the game window. This frees disk space and resets saved game progress stored by sites.

## Build from source

Requirements:

- Windows
- Node.js and npm
- Rust with the `x86_64-pc-windows-msvc` target
- Visual Studio Build Tools 2022 with the "Desktop development with C++" workload

Commands:

```powershell
npm install
npm run tauri dev
npm run tauri build
```

The installer is written to `src-tauri/target/release/bundle/nsis/`. Copy it into `releases/` when making a new version.

## Night Camp low-lag profile

Light Box includes four Night Camp presets:

- **Night Camp Ultra** disables WebGL and many visual effects, crowd rendering, rigs, sound layers, and streaming. This is the lightest option.
- **Night Camp Low** opens the game with `?gl=0`, the old 2D canvas renderer.
- **Night Camp Balanced** keeps WebGL but disables extra GL layers, rigs, crash checks, the intro film, and background run.
- **Night Camp** opens the normal game.

Try Ultra first. On an integrated GPU, it can greatly reduce frame stutter. If the visuals are too plain, try Low, then Balanced.

The launcher also has **Small window on play**. It resizes the window to 1024x640 before opening a game. Return home with `Ctrl+L` to restore 1280x800. Fewer pixels reduce GPU load.

The window uses WebView2 flags that keep the game loop running when the window loses focus, ignore the GPU blocklist, enable GPU rasterization, and force a 1x device scale factor. WebView2 default feature flags are kept. These flags cannot shorten the network path to the game server. They remove client-side stutter that can inflate the in-game ping readout.

The launcher has a Network check panel:

- Ping server sends 20 packets to the game host and shows loss and latency.
- Trace route shows the path to the game host.
- Graphics check reports the WebGL renderer. SwiftShader or Microsoft Basic Render Driver means software rendering, which causes lag.
- A proxy warning appears if proxy environment variables are set.

If ping stays above 100 ms while the ping test is low and graphics are hardware-accelerated, the delay is on the server path. Use Ethernet or 5 GHz Wi-Fi, close downloads, enable router SQM or QoS, and try a nearer server region if the game offers one.

If the game moves to a new path after a patch, edit the Night Camp preset URL. The URL follows the format shown in `presets.json`.

## Bot mode and map finder

Bot mode opens Night Camp in a hidden webview and leaves the launcher visible as a control panel. It uses the game's built-in AUTO features. It removes `bgrun=0` from the URL so the game keeps running while hidden.

Warning: built-in AUTO may break game rules and can get an account banned. Light Box does not cheat, does not automate input, and does not read your account. You must tick the warning checkbox before starting. Use it only if allowed by the game.

The control panel has Start bot, Stop bot, Rescan maps, Show game window, and Hide game window. Status is polled every 2 seconds. Live details show character name, base level, HP, SP, zone, game clock, elapsed run time, and last update time. If no telemetry arrives for 10 seconds, the panel reports a possible stall.

The Map finder reads public client data (`NC.MAPS`, `NC.AREAS`, `NC.MAP_NOTES`) from the hidden page. It shows map name, level band, area, section, and note. Search by map name, area, or monster. No account ID or credentials are used.

If hidden windows throttle the game, stop the bot and use a visible low-graphics preset instead.

## Smart bot

The Smart bot panel uses the game's own APIs. It does not click game buttons.

- **Start smart chain** calls `NC.QuestAuto.start(game)`. The game recommends maps, levels up, gathers, and follows quests.
- **Recommend map** scores reachable maps by route length and monster level. It shows the best ten maps.
- **Level up** farms the best recommended map.
- **Find item** searches public `NC.MATERIALS` and `NC.MAT_DROPS` data. It shows the monster, map, level, and hints. Click a result to hunt.
- **Sell & restock** walks to Uncle Coco, sells sellable materials and gear, then buys red and blue potions.

These are internal game APIs. A game patch can break them. AUTO, hunting, and selling may break game rules. Use at your own risk.

## Performance notes

- One window and one webview are used while playing.
- The frontend is plain HTML, CSS, and JavaScript in `frontend/`. No framework is used.
- GPU acceleration stays enabled because games need WebGL.
- Release builds use size-focused Rust settings and strip debug symbols.
