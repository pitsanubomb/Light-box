#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicBool, Ordering},
    sync::OnceLock,
};

use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    AppHandle, Emitter, Event, Listener, LogicalSize, Manager, WebviewWindow,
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
    try {
      if (window.__TAURI__ && window.__TAURI__.event) {
        var p = window.__TAURI__.event.emit(name, payload);
        if (p && p.catch) p.catch(function () {});
      }
    } catch (e) {}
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
  var setupKey = '';
  var setupStart = Date.now();
  function stateEmit(step, server, character, level) {
    var key = step + '|' + server + '|' + character;
    if (key === setupKey) return;
    setupKey = key;
    emit('setup-state', JSON.stringify({ step: step, server: server, character: character, level: level || 0 }));
  }
  function canTry(key, intervalMs, max) {
    try {
      var raw = sessionStorage.getItem(key);
      var s = raw ? JSON.parse(raw) : { at: 0, n: 0 };
      var now = Date.now();
      if (s.n >= max || now - s.at < intervalMs) return false;
      sessionStorage.setItem(key, JSON.stringify({ at: now, n: s.n + 1 }));
      return true;
    } catch (e) { return false; }
  }
  function setupTick() {
    if (!window.__TAURI__ || !window.__TAURI__.event) return;
    var g = window.NC && window.NC.game, p = g && g.player;
    if (p) {
      stateEmit('playing', (window.NC && NC.Online && NC.Online.origin) || '', p.name || String(p.id || ''), p.lv);
      return;
    }
    var ss = document.querySelector('.ss-root:not([hidden])');
    var cs = document.querySelector('.cs-root:not([hidden])');
    var saved = window.__LB_SETUP__;
    if (ss) {
      stateEmit('server', '', '');
      if (saved && saved.server && canTry('lb.serverTry', 10000, 3) && window.NC && NC.OnlineServers) {
        NC.OnlineServers.list().then(function (list) {
          var match = list.find(function (s) { return s.url === saved.server || s.name === saved.server; });
          if (match && NC.OnlineServers.pick) NC.OnlineServers.pick(match);
        }).catch(function () {});
      }
      return;
    }
    if (cs) {
      stateEmit('character', (window.NC && NC.Online && NC.Online.origin) || '', '');
      if (saved && saved.character && canTry('lb.charTry', 10000, 3)) {
        var plates = document.querySelectorAll('.cs-plates > *');
        for (var i = 0; i < plates.length; i++) {
          if (plates[i].textContent && plates[i].textContent.indexOf(saved.character) >= 0) {
            plates[i].click();
            setTimeout(function () { var b = document.querySelector('.cs-play'); if (b) b.click(); }, 300);
            break;
          }
        }
      }
      return;
    }
    if (Date.now() - setupStart > 30000 && !canTry('lb.setupTimeout', 60000, 1)) {
      emit('ncs-status', 'Setup timeout. Show the game window and choose server or character.');
    }
  }
  var mapsSent = false;
  var telemetryTimer = null;
  function tick() {
    if (!window.__TAURI__ || !window.__TAURI__.event) return;
    setupTick();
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

const SMART_SCRIPT: &str = r#"(function () {
  function emit(name, payload) {
    try {
      if (window.__TAURI__ && window.__TAURI__.event) {
        var p = window.__TAURI__.event.emit(name, payload);
        if (p && p.catch) p.catch(function () {});
      }
    } catch (e) {}
  }
  function status(text) { emit('ncs-status', String(text)); }
  function game() { return window.NC && window.NC.game; }
  function mapName(id) { return (window.NC && NC.MAPS[id] && NC.MAPS[id].name) || id; }
  function route(a, b) {
    if (!window.NC || !NC.MapRoute || !NC.MapRoute.pathTo || a === b) return a === b ? 0 : 99;
    var path = NC.MapRoute.pathTo(a, b);
    return path && path.length > 1 ? path.length - 1 : 99;
  }
  function info(id) {
    try { return window.NC && NC.mapInfo ? NC.mapInfo(id) : null; } catch (e) { return null; }
  }
  function bestMaps() {
    var g = game(), p = g && g.player, out = [];
    if (!p) return out;
    Object.keys((window.NC && NC.MAPS) || {}).forEach(function (id) {
      var M = NC.MAPS[id] || {};
      if (id === 'camp' || M.camp || M.dungeon || M.parent) return;
      var I = info(id);
      if (!I || !I.lv || !I.mons || !I.mons.size) return;
      var lo = I.lv[0], hi = I.lv[1] || lo, r = route(g.mapId, id);
      if (r >= 99 || lo > p.lv + 3) return;
      var score = r * 2 + Math.max(0, lo - p.lv) * 2 + Math.max(0, p.lv - hi) * 0.6;
      out.push({ id: id, name: mapName(id), level: 'Lv ' + lo + '–' + hi, route: r, score: score });
    });
    out.sort(function (a, b) { return a.score - b.score; });
    return out;
  }
  function farmMap(id) {
    var g = game();
    if (!g) { status('Join the game first'); return; }
    if (NC.QuestAuto && NC.QuestAuto.on) NC.QuestAuto.stop('');
    if (NC.Journey && NC.Journey.farm) NC.Journey.farm(g, null, id, true);
    else if (NC.Auto) { if (!NC.Auto.on) NC.Auto.toggle(g); }
    status('Farming ' + mapName(id));
  }
  function findSpecies(sp, p) {
    var g = game(), best = null, bs = Infinity;
    if (!g || !p) return null;
    Object.keys(NC.MAPS || {}).forEach(function (id) {
      var M = NC.MAPS[id] || {};
      if (id === 'camp' || M.camp) return;
      var I = info(id), m = I && I.mons && I.mons.get(sp);
      if (!m) return;
      var lo = (m.lv && m.lv[0]) || 1, r = route(g.mapId, id);
      if (r >= 99) return;
      var s = r * 2 + Math.max(0, lo - p.lv - 2) * 1.5 - (m.w || 0);
      if (s < bs) { bs = s; best = id; }
    });
    return best;
  }
  function sellNow(g) {
    var p = g.player, got = 0, count = 0;
    Object.keys(NC.MATERIALS || {}).forEach(function (id) {
      var M = NC.MATERIALS[id];
      if (!M || M.keep || M.noNpc || M.byHand) return;
      if (NC.BL && NC.BL.isRune && NC.BL.isRune(id)) return;
      if (NC.invLocked && NC.invLocked(id)) return;
      var have = NC.matCount(p, id) || 0;
      var free = NC.Bound && (NC.Bound.npcFree || NC.Bound.free);
      var k = free ? free(p, 'mat:' + id) : have;
      k = Math.min(have, k || 0);
      if (k <= 0) return;
      var value = NC.Econ && NC.Econ.sell ? NC.Econ.sell(g, id, k) : k * (M.price || 0);
      got += value || 0;
      count += k;
      if (k < have) p.mats[id] = have - k;
      else { delete p.mats[id]; if (NC.Bound && NC.Bound.lower) NC.Bound.lower(p, 'mat:' + id, have); }
    });
    if (NC.GEAR && NC.GEAR.saleList && NC.GEAR.sellMany) {
      var pieces = NC.GEAR.saleList(p).map(function (c) { return c.u; });
      if (pieces.length) NC.GEAR.sellMany(g, pieces);
    }
    p.coins = (p.coins || 0) + got;
    if (NC.saveGame) NC.saveGame(g);
    var pots = (NC.Shop && NC.Shop.POTIONS) || [];
    ['red', 'blue'].forEach(function (color) {
      var q = null;
      for (var i = 0; i < pots.length; i++) if (pots[i].id === color || pots[i].color === color) { q = pots[i]; break; }
      if (q && NC.Shop.buy) NC.Shop.buy(g, q.id, color === 'red' ? 10 : 5);
    });
    status('Sold ' + count + ' materials for ' + got + ' coins; potions restocked');
  }
  window.NCSmart = {
    startQuest: function () {
      var g = game();
      if (!g || !g.player) { status('Join the game first'); return; }
      if (NC.QuestAuto && NC.QuestAuto.start) NC.QuestAuto.start(g);
      else status('QuestAuto API unavailable');
      status('Smart quest chain started');
    },
    stopQuest: function () {
      if (NC.QuestAuto && NC.QuestAuto.stop) NC.QuestAuto.stop('Light Box stop');
      status('Smart quest chain stopped');
    },
    recommend: function () { emit('ncs-recommend', JSON.stringify(bestMaps())); },
    levelUp: function () {
      var list = bestMaps();
      if (!list.length) { status('No safe map found'); return; }
      farmMap(list[0].id);
    },
    find: function (arg) {
      var g = game(), p = g && g.player, query = String(arg || '').trim().toLowerCase();
      if (!p) { status('Join the game first'); return; }
      var id = null;
      Object.keys(NC.MATERIALS || {}).forEach(function (key) {
        if (id) return;
        var M = NC.MATERIALS[key] || {};
        if (key.toLowerCase() === query || String(M.name || '').toLowerCase() === query ||
            String(M.name || '').toLowerCase().indexOf(query) >= 0 && query.length >= 3) id = key;
      });
      if (!id) { status('Item not found: ' + arg); return; }
      var sources = [];
      Object.keys(NC.MAT_DROPS || {}).forEach(function (sp) {
        var rows = NC.MAT_DROPS[sp] || [];
        if (!rows.some(function (r) { return r[0] === id; })) return;
        var map = findSpecies(sp, p);
        if (!map) return;
        var I = info(map), m = I && I.mons && I.mons.get(sp);
        sources.push({ monster: (NC.MONSTERS[sp] || {}).name || sp, map: map, mapName: mapName(map),
          level: m && m.lv ? ('Lv ' + m.lv[0] + '–' + m.lv[1]) : '', species: sp });
      });
      var where = NC.MapDrops && NC.MapDrops.whereLines ? NC.MapDrops.whereLines(id, 3) : [];
      emit('ncs-find', JSON.stringify({ id: id, name: (NC.MATERIALS[id] || {}).name || id, sources: sources, where: where }));
    },
    sell: function () {
      var g = game(), npc = NC.Shop && NC.Shop.npc;
      if (!g || !g.player || !npc) { status('Join the game first'); return; }
      if (NC.Shop.canTrade && NC.Shop.canTrade(g)) { sellNow(g); return; }
      NC.Travel.go(g, { map: 'camp', x: npc.x, y: npc.y + 90, r: 140, name: 'Uncle Coco',
        done: function (gg) { sellNow(gg); } });
      status('Walking to Uncle Coco to sell and restock');
    },
    hunt: function (arg) {
      try {
        var data = JSON.parse(arg);
        if (data && data.map) farmMap(data.map);
        else status('No map in hunt target');
      } catch (e) { status('Bad hunt target'); }
    },
    probe: function () {
      var g = game(), p = g && g.player;
      emit('api-probe', JSON.stringify({
        NCSmart: !!window.NCSmart,
        QuestAuto: !!(window.NC && NC.QuestAuto),
        Auto: !!(window.NC && NC.Auto),
        Travel: !!(window.NC && NC.Travel),
        mapInfo: !!(window.NC && NC.mapInfo),
        MAT_DROPS: !!(window.NC && NC.MAT_DROPS),
        MapDrops: !!(window.NC && NC.MapDrops),
        Econ: !!(window.NC && NC.Econ),
        Shop: !!(window.NC && NC.Shop),
        ServerSelect: !!(window.NC && NC.ServerSelect),
        OnlineServers: !!(window.NC && NC.OnlineServers),
        CharSel: !!(window.NC && NC.CharSel),
        inGame: !!p
      }));
      emit('ncs-status', 'IPC test OK');
    },
    saveSetup: function () {
      var g = game(), p = g && g.player;
      if (!p) { status('Enter the game first'); return; }
      emit('setup-state', JSON.stringify({ step: 'playing',
        server: (window.NC && NC.Online && NC.Online.origin) || '',
        character: p.name || String(p.id || ''), level: p.lv || 0 }));
    }
  };
})();"#;

static HOME_URL: OnceLock<String> = OnceLock::new();
static AUTO_STARTED: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct Preset {
    name: String,
    url: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct SavedSetup {
    server: String,
    character: String,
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

fn setup_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("setup.json"))
}

#[tauri::command]
fn load_setup(app: AppHandle) -> Result<Option<SavedSetup>, String> {
    let path = setup_path(&app)?;
    if !path.exists() {
        return Ok(None);
    }
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

#[tauri::command]
fn save_setup(app: AppHandle, server: String, character: String) -> Result<(), String> {
    let setup = SavedSetup { server, character };
    let text = serde_json::to_string_pretty(&setup).map_err(|e| e.to_string())?;
    fs::write(setup_path(&app)?, text).map_err(|e| e.to_string())
}

#[tauri::command]
fn clear_setup(app: AppHandle) -> Result<(), String> {
    let path = setup_path(&app)?;
    if path.exists() {
        fs::remove_file(path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn default_game_url() -> String {
    NIGHTCAMP_ULTRA_URL.replace("&bgrun=0", "")
}

#[tauri::command]
fn reset_bot(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        navigate_home(&window);
    }
    Ok(())
}

#[tauri::command]
fn boost_bot() -> Result<(), String> {
    Ok(())
}

fn log_line(line: &str) {
    use std::io::Write;
    let path = std::env::var("APPDATA")
        .map(|p| PathBuf::from(p).join("com.lightbox.player").join("lightbox.log"))
        .unwrap_or_else(|_| PathBuf::from("lightbox.log"));
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{} {}", chrono_stamp(), line);
    }
}

#[tauri::command]
fn write_log(app: AppHandle, line: String) -> Result<(), String> {
    let _ = app;
    log_line(&line);
    Ok(())
}

fn chrono_stamp() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    format!("{secs}")
}

fn home_url() -> String {
    HOME_URL
        .get()
        .cloned()
        .unwrap_or_else(|| "http://tauri.localhost/".to_string())
}

fn navigate_home(window: &WebviewWindow) {
    AUTO_STARTED.store(false, Ordering::SeqCst);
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
        "smart_start" | "smart_stop" | "smart_recommend" | "smart_sell" => {
            smart_menu_action(app, action);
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
    let parsed = Url::parse(url.trim()).map_err(|e| e.to_string())?;
    match parsed.scheme() {
        "http" | "https" => {}
        _ => return Err("Only http and https URLs are allowed".to_string()),
    }
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "main window not found".to_string())?;
    window.navigate(parsed).map_err(|e| e.to_string())
}

#[tauri::command]
fn stop_bot(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        navigate_home(&window);
    }
    Ok(())
}

#[tauri::command]
fn bot_status(app: AppHandle) -> bool {
    if let Some(window) = app.get_webview_window("main") {
        return window
            .url()
            .map(|url| url.host_str().unwrap_or("").contains("nightcamp"))
            .unwrap_or(false);
    }
    false
}

#[tauri::command]
fn rescan_maps(app: AppHandle) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "main window not found".to_string())?;
    window.eval(BOT_SCRIPT).map_err(|e| e.to_string())
}

#[tauri::command]
fn show_bot(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        window.show().map_err(|e| e.to_string())?;
        window.set_focus().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn hide_bot(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        navigate_home(&window);
    }
    Ok(())
}

#[tauri::command]
fn smart_call(app: AppHandle, action: String, arg: String) -> Result<(), String> {
    let allowed = [
        "startQuest",
        "stopQuest",
        "recommend",
        "levelUp",
        "find",
        "sell",
        "hunt",
        "probe",
        "saveSetup",
    ];
    if !allowed.contains(&action.as_str()) {
        return Err("Unknown smart action".to_string());
    }
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "main window not found".to_string())?;
    window
        .eval(&format!("window.NCSmart.{action}({arg:?})"))
        .map_err(|e| e.to_string())
}

fn smart_menu_action(app: &AppHandle, action: &str) {
    let script = match action {
        "smart_start" => "window.NCSmart.startQuest()",
        "smart_stop" => "window.NCSmart.stopQuest()",
        "smart_recommend" => "window.NCSmart.recommend()",
        "smart_sell" => "window.NCSmart.sell()",
        _ => return,
    };
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.eval(script);
    }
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
    std::panic::set_hook(Box::new(|info| {
        log_line(&format!("PANIC: {info}"));
    }));
    log_line("app start");

    tauri::Builder::default()
        .plugin(shortcuts_plugin())
        .setup(|app| {
            for shortcut in ["Ctrl+L", "Alt+Left", "Ctrl+R", "F11"] {
                let _ = app.global_shortcut().register(shortcut);
            }

            let config = app.config().app.windows[0].clone();
            let saved_setup = load_setup(app.handle().clone()).unwrap_or(None);
            let setup_json = serde_json::to_string(&saved_setup).unwrap_or_else(|_| "null".to_string());
            let init_script = format!("window.__LB_SETUP__ = {setup_json};\n{BOT_SCRIPT}\n{SMART_SCRIPT}");

            let window = WebviewWindowBuilder::from_config(app.handle(), &config)?
                .initialization_script(&init_script)
                .build()?;

            if let Ok(url) = window.url() {
                let _ = HOME_URL.set(url.to_string());
            }

            let home = MenuItem::with_id(app, "home", "Home (Ctrl+L)", true, None::<&str>)?;
            let back = MenuItem::with_id(app, "back", "Back (Alt+Left)", true, None::<&str>)?;
            let reload = MenuItem::with_id(app, "reload", "Reload (Ctrl+R)", true, None::<&str>)?;
            let fullscreen = MenuItem::with_id(app, "fullscreen", "Fullscreen (F11)", true, None::<&str>)?;
            let smart_start = MenuItem::with_id(app, "smart_start", "Smart: Start chain", true, None::<&str>)?;
            let smart_stop = MenuItem::with_id(app, "smart_stop", "Smart: Stop chain", true, None::<&str>)?;
            let smart_recommend = MenuItem::with_id(app, "smart_recommend", "Smart: Recommend map", true, None::<&str>)?;
            let smart_sell = MenuItem::with_id(app, "smart_sell", "Smart: Sell & restock", true, None::<&str>)?;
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
                    &smart_start,
                    &smart_stop,
                    &smart_recommend,
                    &smart_sell,
                    &PredefinedMenuItem::separator(app)?,
                    &presets,
                    &clear,
                    &PredefinedMenuItem::separator(app)?,
                    &PredefinedMenuItem::quit(app, None)?,
                ],
            )?;

            window.set_menu(menu)?;

            let handle = app.handle().clone();
            let forwards = [
                ("bot-map-data", "bot-maps"),
                ("bot-telemetry", "bot-telemetry"),
                ("setup-state", "setup-state"),
                ("ncs-status", "ncs-status"),
                ("ncs-recommend", "ncs-recommend"),
                ("ncs-find", "ncs-find"),
                ("api-probe", "api-probe"),
            ];
            for (from, to) in forwards {
                let target = to.to_string();
                let app_handle = handle.clone();
                app.listen(from, move |event: Event| {
                    if let Some(main) = app_handle.get_webview_window("main") {
                        let _ = main.emit(&target, event.payload());
                    }
                });
            }

            let setup_handle = handle.clone();
            app.listen("setup-state", move |event: Event| {
                let payload = event.payload();
                if let Ok(value) = serde_json::from_str::<serde_json::Value>(payload) {
                    if value["step"].as_str() == Some("playing") {
                        let server = value["server"].as_str().unwrap_or("").to_string();
                        let character = value["character"].as_str().unwrap_or("").to_string();
                        if !server.is_empty() && !character.is_empty() {
                            let _ = save_setup(setup_handle.clone(), server, character);
                        }
                        if !AUTO_STARTED.swap(true, Ordering::SeqCst) {
                            if let Some(main) = setup_handle.get_webview_window("main") {
                                let _ = main.eval("window.NCSmart.startQuest()");
                            }
                        }
                    }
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
            hide_bot,
            smart_call,
            default_game_url,
            load_setup,
            save_setup,
            clear_setup,
            boost_bot,
            reset_bot,
            write_log
        ])
        .run(tauri::generate_context!())
        .expect("error while running Light Box");
}
