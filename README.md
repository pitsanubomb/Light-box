# Light Box

Dedicated Windows client for Night Camp. One window, no bot, no URL bar, no extra services.

## Download

`https://github.com/pitsanubomb/Light-box/raw/main/releases/Light-Box_0.4.0_x64-setup.exe`

Verify with `releases/Light-Box_0.4.0_x64-setup.exe.sha256`.

## How to use

1. Install and open Light Box.
2. Click **Play Night Camp**.
3. The game opens in the same window with performance settings applied.
4. Press `Ctrl+L` to return to the launcher.

Menu: Home, Back, Reload, Fullscreen, Clear game data, Quit.

Keyboard: `Ctrl+L` home, `Alt+Left` back, `Ctrl+R` reload, `F11` fullscreen.

## Performance settings

- WebView2 GPU rasterization and blocklist bypass enabled.
- Background throttling flags disabled.
- Device scale forced to 1x.
- Game URL uses Night Camp's low-graphics flags: `gl=0`, no intro, no crowd, no rigs, no extra effects, no background run.

## Build

```powershell
npm install
npm run tauri build
```
