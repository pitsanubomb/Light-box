#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{fs, path::PathBuf, process::Command, sync::OnceLock};

use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    AppHandle, Emitter, Event, Listener, LogicalSize, Manager, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};
use tauri::async_runtime::spawn_blocking;
use tauri_plugin_global_shortcut::{Builder as ShortcutBuilder, GlobalShortcutExt, ShortcutState};
use url::Url;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

const NIGHTCAMP_URL: &str = "https://play.nightcamp.app/game-20261129-1955/index.html?online=https://d3r3u4zj8ommjo.cloudfront.net&serverkey=nightcamp-local-key";
const NIGHTCAMP_LOW_URL: &str = "https://play.nightcamp.app/game-20261129-1955/index.html?online=https://d3r3u4zj8ommjo.cloudfront.net&serverkey=nightcamp-local-key&gl=0&intro=0&bgrun=0";
const NIGHTCAMP_BALANCED_URL: &str = "https://play.nightcamp.app/game-20261129-1955/index.html?online=https://d3r3u4zj8ommjo.cloudfront.net&serverkey=nightcamp-local-key&gllayers=0&glrig=0&crash=0&glflags=0&intro=0";
const NIGHTCAMP_ULTRA_URL: &str = "https://play.nightcamp.app/game-20261129-1955/index.html?online=https://d3r3u4zj8ommjo.cloudfront.net&serverkey=nightcamp-local-key&gl=0&intro=0&bgrun=0&crowd=0&meshrig=0&spine=0&spinehero=0&spineothers=0&petspine=0&maple=0&dmgfx=0&hitsfx=0&wpnhd=0&wcard=0&wmreal=0&mmreal=0&questauto=0&roadclear=0&stream=0";
const NIGHTCAMP_HOST: &str = "d3r3u4zj8ommjo.cloudfront.net";

const DEFAULT_PRESETS: &str = r#"[
  { "name": "Night Camp Ultra", "url": "https://play.nightcamp.app/game-20261129-1955/index.html?online=https://d3r3u4zj8ommjo.cloudfront.net&serverkey=nightcamp-local-key&gl=0&intro=0&bgrun=0&crowd=0&meshrig=0&spine=0&spinehero=0&spineothers=0&petspine=0&maple=0&dmgfx=0&hitsfx=0&wpnhd=0&wcard=0&wmreal=0&mmreal=0&questauto=0&roadclear=0&stream=0" },
  { "name": "Night Camp Low", "url": "https://play.nightcamp.app/game-20261129-1955/index.html?online=https://d3r3u4zj8ommjo.cloudfront.net&serverkey=nightcamp-local-key&gl=0&intro=0&bgrun=0" },
  { "name": "Night Camp Balanced", "url": "https://play.nightcamp.app/game-20261129-1955/index.html?online=https://d3r3u4zj8ommjo.cloudfront.net&serverkey=nightcamp-local-key&gllayers=0&glrig=0&crash=0&glflags=0&intro=0" },
  { "name": "Night Camp", "url": "https://play.nightcamp.app/game-20261129-1955/index.html?online=https://d3r3u4zj8ommjo.cloudfront.net&serverkey=nightcamp-local-key" },
  { "name": "Poki", "url": "https://poki.com" },
  { "name": "CrazyGames", "url": "https://www.crazygames.com" }
]"#;

const BOT_SCRIPT: &str = r#"(function () {
  function emit(name, payload) {
    if (window.__TAURI__ && window.__TAURI__.event) {
      window.__TAURI__.event.emit(name, payload);
    }
  }
  function text(id) {
    var el = document.getElementById(id);
    return el ? String(el.textContent || '').trim() : '';
  }
  function sendMaps() {
    if (!window.NC || !window.NC.MAPS) return false;
    try {
      var maps = Object.keys(window.NC.MAPS).map(function (id) {
        var m = window.NC.MAPS[id] || {};
        var note = (window.NC.MAP_NOTES && window.NC.MAP_NOTES[id]) || '';
        return {
          id: id,
          name: m.name || '',
          level: m.lvText || '',
          area: m.area || '',
          section: m.sec || '',
          note: String(note)
        };
      });
      emit('bot-map-data', JSON.stringify(maps));
      return true;
    } catch (e) {
      return false;
    }
  }
  function sendTelemetry() {
    try {
      var world = window.NC && window.NC.game && window.NC.game.world;
      emit('bot-telemetry', JSON.stringify({
        name: text('cname'),
        level: text('clv'),
        jobLevel: text('cjlv'),
        hp: text('hptext'),
        sp: text('sptext'),
        zone: text('zonelbl'),
        clock: text('time'),
        mapId: world && (world.id || world.name) ? String(world.id || world.name) : ''
      }));
    } catch (e) {}
  }
  var mapsSent = false;
  var telemetryTimer = null;
  function tick() {
    if (!window.__TAURI__ || !window.__TAURI__.event) return;
    if (!mapsSent) mapsSent = sendMaps();
    if (!telemetryTimer && document.getElementById('time')) {
      telemetryTimer = setInterval(sendTelemetry, 2000);
      sendTelemetry();
    }
  }
  tick();
  var boot = setInterval(tick, 1000);
  setTimeout(function () { clearInterval(boot); }, 180000);
})();"#;

static HOME_URL: OnceLock<String> = OnceLock::new();

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct Preset {
    name: String,
    url: String,
}

fn presets_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("presets.json"))
}

fn ensure_presets_file(app: &AppHandle) -> Result<PathBuf, String> {
    let path = presets_path(app)?;
    if !path.exists() {
        fs::write(&path, DEFAULT_PRESETS).map_err(|e| e.to_string())?;
    }
    Ok(path)
}

fn home_url() -> String {
    HOME_URL
        .get()
        .cloned()
        .unwrap_or_else(|| "http://tauri.localhost/".to_string())
}

fn navigate_home(window: &WebviewWindow) {
    let _ = window.set_size(LogicalSize::new(1280.0, 800.0));
    let target = home_url();
    let _ = window.eval(&format!("window.location.href = {target:?}"));
}

fn navigate_back(window: &WebviewWindow) {
    let _ = window.eval("window.history.back()");
}

fn navigate_reload(window: &WebviewWindow) {
    let _ = window.eval("window.location.reload()");
}

fn toggle_fullscreen(window: &WebviewWindow) {
    if let Ok(current) = window.is_fullscreen() {
        let _ = window.set_fullscreen(!current);
    }
}

fn handle_action(app: &AppHandle, action: &str) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };

    match action {
        "home" => navigate_home(&window),
        "back" => navigate_back(&window),
        "reload" => navigate_reload(&window),
        "fullscreen" => toggle_fullscreen(&window),
        "clear" => {
            let _ = window.clear_all_browsing_data();
        }
        "presets" => {
            let _ = open_presets_file(app.clone());
        }
        _ => {}
    }
}

#[tauri::command]
fn open_url(window: WebviewWindow, url: String) -> Result<(), String> {
    let parsed = Url::parse(url.trim()).map_err(|e| e.to_string())?;
    match parsed.scheme() {
        "http" | "https" => {}
        _ => return Err("Only http and https URLs are allowed".to_string()),
    }
    window.navigate(parsed).map_err(|e| e.to_string())
}

#[tauri::command]
fn go_home(window: WebviewWindow) -> Result<(), String> {
    navigate_home(&window);
    Ok(())
}

#[tauri::command]
fn go_back(window: WebviewWindow) -> Result<(), String> {
    navigate_back(&window);
    Ok(())
}

#[tauri::command]
fn reload_page(window: WebviewWindow) -> Result<(), String> {
    navigate_reload(&window);
    Ok(())
}

#[tauri::command]
fn set_window_size(window: WebviewWindow, width: u32, height: u32) -> Result<(), String> {
    if window.is_fullscreen().unwrap_or(false) {
        window.set_fullscreen(false).map_err(|e| e.to_string())?;
    }
    window
        .set_size(LogicalSize::new(width as f64, height as f64))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn set_fullscreen(window: WebviewWindow, value: bool) -> Result<(), String> {
    window.set_fullscreen(value).map_err(|e| e.to_string())
}

#[tauri::command]
fn toggle_window_fullscreen(window: WebviewWindow) -> Result<(), String> {
    toggle_fullscreen(&window);
    Ok(())
}

#[tauri::command]
fn clear_game_data(window: WebviewWindow) -> Result<(), String> {
    window
        .clear_all_browsing_data()
        .map_err(|e| e.to_string())
}

async fn run_process(program: &str, args: Vec<String>) -> Result<String, String> {
    let program = program.to_string();
    let result = spawn_blocking(move || {
        let mut command = Command::new(&program);
        command.args(&args);
        #[cfg(windows)]
        command.creation_flags(0x0800_0000);
        let output = command.output().map_err(|e| e.to_string())?;
        let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        Ok::<String, String>(if stdout.trim().is_empty() { stderr } else { stdout })
    })
    .await
    .map_err(|e| e.to_string())?;
    result
}

#[tauri::command]
async fn ping_host() -> Result<String, String> {
    run_process("ping", vec!["-n".into(), "20".into(), NIGHTCAMP_HOST.into()]).await
}

#[tauri::command]
async fn trace_host() -> Result<String, String> {
    run_process(
        "tracert",
        vec![
            "-d".into(),
            "-h".into(),
            "15".into(),
            "-w".into(),
            "500".into(),
            NIGHTCAMP_HOST.into(),
        ],
    )
    .await
}

#[tauri::command]
fn proxy_warning() -> String {
    let keys = [
        "HTTP_PROXY",
        "HTTPS_PROXY",
        "ALL_PROXY",
        "http_proxy",
        "https_proxy",
        "all_proxy",
    ];
    let mut found = Vec::new();
    for key in keys {
        if let Ok(value) = std::env::var(key) {
            if !value.trim().is_empty() {
                found.push(format!("{key}={value}"));
            }
        }
    }
    if found.is_empty() {
        String::new()
    } else {
        format!("Proxy variables set: {}", found.join(", "))
    }
}

#[tauri::command]
fn read_presets(app: AppHandle) -> Result<Vec<Preset>, String> {
    let path = ensure_presets_file(&app)?;
    let text = fs::read_to_string(path.clone()).map_err(|e| e.to_string())?;
    let mut presets: Vec<Preset> = serde_json::from_str(&text).map_err(|e| e.to_string())?;

    let before = serde_json::to_string(&presets).map_err(|e| e.to_string())?;

    let mut kept: Vec<Preset> = presets
        .into_iter()
        .filter(|preset| {
            !(preset.name.to_lowercase().contains("nightcamp")
                || preset.url.contains("nightcamp.app"))
        })
        .collect();

    let mut canonical = vec![
        Preset {
            name: "Night Camp Ultra".to_string(),
            url: NIGHTCAMP_ULTRA_URL.to_string(),
        },
        Preset {
            name: "Night Camp Low".to_string(),
            url: NIGHTCAMP_LOW_URL.to_string(),
        },
        Preset {
            name: "Night Camp Balanced".to_string(),
            url: NIGHTCAMP_BALANCED_URL.to_string(),
        },
        Preset {
            name: "Night Camp".to_string(),
            url: NIGHTCAMP_URL.to_string(),
        },
    ];
    canonical.append(&mut kept);
    presets = canonical;

    let after = serde_json::to_string(&presets).map_err(|e| e.to_string())?;
    if before != after {
        let updated = serde_json::to_string_pretty(&presets).map_err(|e| e.to_string())?;
        fs::write(path, updated).map_err(|e| e.to_string())?;
    }

    Ok(presets)
}

#[tauri::command]
fn write_presets(app: AppHandle, presets: Vec<Preset>) -> Result<(), String> {
    let path = presets_path(&app)?;
    let text = serde_json::to_string_pretty(&presets).map_err(|e| e.to_string())?;
    fs::write(path, text).map_err(|e| e.to_string())
}

#[tauri::command]
fn open_presets_file(app: AppHandle) -> Result<(), String> {
    let path = ensure_presets_file(&app)?;
    Command::new("notepad")
        .arg(path)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn presets_location(app: AppHandle) -> Result<String, String> {
    Ok(ensure_presets_file(&app)?.to_string_lossy().into_owned())
}

#[tauri::command]
async fn start_bot(app: AppHandle, url: String) -> Result<(), String> {
    if app.get_webview_window("bot").is_some() {
        return Ok(());
    }

    let parsed = Url::parse(url.trim()).map_err(|e| e.to_string())?;
    match parsed.scheme() {
        "http" | "https" => {}
        _ => return Err("Only http and https URLs are allowed".to_string()),
    }

    let data_dir = app
        .path()
        .app_local_data_dir()
        .map_err(|e| e.to_string())?
        .join("bot-webview");
    fs::create_dir_all(&data_dir).map_err(|e| e.to_string())?;

    WebviewWindowBuilder::new(&app, "bot", WebviewUrl::External(parsed))
        .title("Night Camp Bot")
        .visible(false)
        .focused(false)
        .skip_taskbar(true)
        .data_directory(data_dir)
        .initialization_script(BOT_SCRIPT)
        .build()
        .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
fn stop_bot(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("bot") {
        window.close().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn bot_status(app: AppHandle) -> bool {
    app.get_webview_window("bot").is_some()
}

#[tauri::command]
fn rescan_maps(app: AppHandle) -> Result<(), String> {
    let window = app
        .get_webview_window("bot")
        .ok_or_else(|| "Bot is not running".to_string())?;
    window.eval(BOT_SCRIPT).map_err(|e| e.to_string())
}

#[tauri::command]
fn show_bot(app: AppHandle) -> Result<(), String> {
    let window = app
        .get_webview_window("bot")
        .ok_or_else(|| "Bot is not running".to_string())?;
    window.show().map_err(|e| e.to_string())?;
    window.set_focus().map_err(|e| e.to_string())
}

#[tauri::command]
fn hide_bot(app: AppHandle) -> Result<(), String> {
    let window = app
        .get_webview_window("bot")
        .ok_or_else(|| "Bot is not running".to_string())?;
    window.hide().map_err(|e| e.to_string())
}

fn shortcuts_plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    ShortcutBuilder::<tauri::Wry>::new()
        .with_handler(|app, shortcut, event| {
            if event.state != ShortcutState::Pressed {
                return;
            }
            let key = shortcut.to_string().to_lowercase().replace(' ', "");
            let action = match key.as_str() {
                "ctrl+l" => "home",
                "alt+left" => "back",
                "ctrl+r" => "reload",
                "f11" => "fullscreen",
                _ => return,
            };
            handle_action(app, action);
        })
        .build()
}

fn main() {
    tauri::Builder::default()
        .plugin(shortcuts_plugin())
        .setup(|app| {
            for shortcut in ["Ctrl+L", "Alt+Left", "Ctrl+R", "F11"] {
                let _ = app.global_shortcut().register(shortcut);
            }

            let window = app
                .get_webview_window("main")
                .expect("main window is configured");

            if let Ok(url) = window.url() {
                let _ = HOME_URL.set(url.to_string());
            }

            let home = MenuItem::with_id(app, "home", "Home (Ctrl+L)", true, None::<&str>)?;
            let back = MenuItem::with_id(app, "back", "Back (Alt+Left)", true, None::<&str>)?;
            let reload = MenuItem::with_id(app, "reload", "Reload (Ctrl+R)", true, None::<&str>)?;
            let fullscreen = MenuItem::with_id(app, "fullscreen", "Fullscreen (F11)", true, None::<&str>)?;
            let presets = MenuItem::with_id(app, "presets", "Edit presets file", true, None::<&str>)?;
            let clear = MenuItem::with_id(app, "clear", "Clear game data", true, None::<&str>)?;

            let menu = Menu::with_items(
                app,
                &[
                    &home,
                    &back,
                    &reload,
                    &fullscreen,
                    &PredefinedMenuItem::separator(app)?,
                    &presets,
                    &clear,
                    &PredefinedMenuItem::separator(app)?,
                    &PredefinedMenuItem::quit(app, None)?,
                ],
            )?;

            window.set_menu(menu)?;

            let handle = app.handle().clone();
            let telemetry_handle = handle.clone();
            app.listen("bot-map-data", move |event: Event| {
                if let Some(main) = telemetry_handle.get_webview_window("main") {
                    let _ = main.emit("bot-maps", event.payload());
                }
            });

            app.listen("bot-telemetry", move |event: Event| {
                if let Some(main) = handle.get_webview_window("main") {
                    let _ = main.emit("bot-telemetry", event.payload());
                }
            });

            Ok(())
        })
        .on_menu_event(|app, event| {
            let action = event.id().as_ref();
            handle_action(app, action);
        })
        .invoke_handler(tauri::generate_handler![
            open_url,
            go_home,
            go_back,
            reload_page,
            set_window_size,
            set_fullscreen,
            toggle_window_fullscreen,
            clear_game_data,
            read_presets,
            write_presets,
            open_presets_file,
            presets_location,
            ping_host,
            trace_host,
            proxy_warning,
            start_bot,
            stop_bot,
            bot_status,
            rescan_maps,
            show_bot,
            hide_bot
        ])
        .run(tauri::generate_context!())
        .expect("error while running Light Box");
}
