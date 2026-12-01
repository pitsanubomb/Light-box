#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::OnceLock;

use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    AppHandle, LogicalSize, Manager, WebviewWindow,
};
use tauri_plugin_global_shortcut::{Builder as ShortcutBuilder, GlobalShortcutExt, ShortcutState};
use url::Url;

const GAME_URL: &str = "https://play.nightcamp.app/game-20261129-1955/index.html?online=https://d3r3u4zj8ommjo.cloudfront.net&serverkey=nightcamp-local-key&gl=0&intro=0&bgrun=0&crowd=0&meshrig=0&spine=0&spinehero=0&spineothers=0&petspine=0&maple=0&dmgfx=0&hitsfx=0&wpnhd=0&wcard=0&wmreal=0&mmreal=0&questauto=0&roadclear=0&stream=0";

static HOME_URL: OnceLock<String> = OnceLock::new();

fn home_url() -> String {
    HOME_URL
        .get()
        .cloned()
        .unwrap_or_else(|| "http://tauri.localhost/".to_string())
}

fn navigate_home(window: &WebviewWindow) {
    let _ = window.set_size(LogicalSize::new(1024.0, 640.0));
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
        _ => {}
    }
}

#[tauri::command]
fn play_game(window: WebviewWindow) -> Result<(), String> {
    let parsed = Url::parse(GAME_URL).map_err(|e| e.to_string())?;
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
            let fullscreen =
                MenuItem::with_id(app, "fullscreen", "Fullscreen (F11)", true, None::<&str>)?;
            let clear = MenuItem::with_id(app, "clear", "Clear game data", true, None::<&str>)?;

            let menu = Menu::with_items(
                app,
                &[
                    &home,
                    &back,
                    &reload,
                    &fullscreen,
                    &PredefinedMenuItem::separator(app)?,
                    &clear,
                    &PredefinedMenuItem::separator(app)?,
                    &PredefinedMenuItem::quit(app, None)?,
                ],
            )?;

            window.set_menu(menu)?;
            Ok(())
        })
        .on_menu_event(|app, event| {
            let action = event.id().as_ref();
            handle_action(app, action);
        })
        .invoke_handler(tauri::generate_handler![
            play_game,
            go_home,
            go_back,
            reload_page,
            set_fullscreen,
            toggle_window_fullscreen,
            clear_game_data
        ])
        .run(tauri::generate_context!())
        .expect("error while running Light Box");
}
