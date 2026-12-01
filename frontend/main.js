const core = window.__TAURI__ && window.__TAURI__.core;
const events = window.__TAURI__ && window.__TAURI__.event;
const invoke = (command, args = {}) => core.invoke(command, args);
const log = (line) => invoke('write_log', { line }).catch(() => {});

const el = (id) => document.getElementById(id);
const statusText = el('status');
const setupBadge = el('setupBadge');
const botDetails = el('botDetails');
const detailName = el('detailName');
const detailLevel = el('detailLevel');
const detailHp = el('detailHp');
const detailSp = el('detailSp');
const detailZone = el('detailZone');
const detailClock = el('detailClock');
const detailElapsed = el('detailElapsed');
const detailUpdate = el('detailUpdate');
const detailError = el('detailError');
const mapSearch = el('mapSearch');
const mapList = el('mapList');
const mapCount = el('mapCount');
const smartOutput = el('smartOutput');
const smartTargets = el('smartTargets');
const smartItem = el('smartItem');
const diagOutput = el('diagOutput');
const proxyWarning = el('proxyWarning');

let defaultUrl = '';
let botMaps = [];
let botRunning = false;
let botStartedAt = null;
let lastTelemetryAt = null;
let setupDone = false;
let autoStarted = false;
let staleShown = false;
let step = 'unknown';

function setStatus(text) {
  statusText.textContent = text || '';
}

function setBadge(text, ok) {
  setupBadge.textContent = text;
  setupBadge.classList.toggle('ok', !!ok);
}

function formatElapsed() {
  if (!botStartedAt) return '0s';
  const seconds = Math.max(0, Math.floor((Date.now() - botStartedAt) / 1000));
  if (seconds < 60) return `${seconds}s`;
  return `${Math.floor(seconds / 60)}m ${seconds % 60}s`;
}

function updateDetails() {
  botDetails.hidden = !botRunning;
  detailElapsed.textContent = formatElapsed();
  detailUpdate.textContent = lastTelemetryAt ? new Date(lastTelemetryAt).toLocaleTimeString() : '-';

  const stale = botRunning && (!lastTelemetryAt || Date.now() - lastTelemetryAt > 10000);
  if (!botRunning) {
    detailError.textContent = '';
    return;
  }
  if (stale) {
    detailError.textContent = 'No game update for 10 seconds. Bot may be stalled.';
    if (!staleShown) {
      staleShown = true;
      setStatus('Bot running, but no game update. Showing game window.');
      invoke('show_bot').catch(() => {});
    }
  } else {
    detailError.textContent = '';
    staleShown = false;
  }
}

async function refreshBotStatus() {
  try {
    botRunning = await invoke('bot_status');
    if (botRunning && !botStartedAt) botStartedAt = Date.now();
    if (!botRunning) {
      botStartedAt = null;
      lastTelemetryAt = null;
      autoStarted = false;
    }
    updateDetails();
  } catch {
    botRunning = false;
    updateDetails();
  }
}

async function smartAction(action, arg = '') {
  if (!botRunning) {
    await startBot(false);
  }
  try {
    await invoke('smart_call', { action, arg });
    smartOutput.textContent = `Command sent: ${action}`;
  } catch (error) {
    smartOutput.textContent = String(error);
  }
}

async function startBot(forceVisible) {
  log(`startBot forceVisible=${forceVisible}`);
  try {
    if (forceVisible) {
      await invoke('clear_setup');
      setupDone = false;
      setBadge('Setup needed', false);
    }
    const needSetup = forceVisible || !setupDone;
    if (!botRunning) {
      await invoke('start_bot', { url: defaultUrl, visible: needSetup });
      botRunning = true;
      botStartedAt = Date.now();
      lastTelemetryAt = null;
    } else if (needSetup) {
      await invoke('show_bot');
    }
    if (needSetup) {
      setStatus('Setup: choose server, then character. Click I\'m ready when in game.');
    } else {
      setStatus('Reselecting saved server and character...');
    }
    refreshBotStatus();
  } catch (error) {
    setStatus(String(error));
  }
}

function renderMaps() {
  const query = mapSearch.value.trim().toLowerCase();
  const shown = botMaps.filter((map) => {
    const hay = `${map.name} ${map.area} ${map.level} ${map.note}`.toLowerCase();
    return !query || hay.includes(query);
  });
  mapCount.textContent = `${shown.length} of ${botMaps.length} maps`;
  mapList.replaceChildren();
  for (const map of shown) {
    const card = document.createElement('div');
    card.className = 'map-card';
    const title = document.createElement('b');
    title.textContent = map.name || map.id;
    const detail = document.createElement('span');
    const parts = [map.level, map.area ? `Area ${map.area}` : '', map.section ? `Sec ${map.section}` : ''].filter(Boolean);
    detail.textContent = `${parts.join(' · ')}\n${map.note || ''}`;
    card.append(title, detail);
    mapList.append(card);
  }
  if (!shown.length) {
    const empty = document.createElement('p');
    empty.className = 'muted';
    empty.textContent = botMaps.length ? 'No map matches that search.' : 'Start the bot to load map data.';
    mapList.append(empty);
  }
}

function renderSmartTargets(items, kind) {
  smartTargets.replaceChildren();
  for (const item of items) {
    const button = document.createElement('button');
    button.type = 'button';
    button.textContent = kind === 'map' ? `${item.name} · ${item.level}` : `${item.monster} → ${item.mapName || item.map}`;
    button.addEventListener('click', () => {
      const target = kind === 'map' ? { map: item.id } : { map: item.map };
      smartAction('hunt', JSON.stringify(target));
    });
    smartTargets.append(button);
  }
}

async function runDiagnostic(command, label) {
  diagOutput.textContent = `${label}...`;
  try {
    diagOutput.textContent = await invoke(command);
  } catch (error) {
    diagOutput.textContent = String(error);
  }
}

function graphicsCheck() {
  const canvas = document.createElement('canvas');
  const gl = canvas.getContext('webgl2') || canvas.getContext('webgl');
  if (!gl) return 'WebGL unavailable.';
  const debug = gl.getExtension('WEBGL_debug_renderer_info');
  const renderer = debug ? gl.getParameter(debug.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER);
  const software = /swiftshader|basic render|software|llvmpipe/i.test(renderer || '');
  return `Renderer: ${renderer}\nSoftware rendering: ${software ? 'YES - expect lag' : 'No'}`;
}

async function afterGameEntry(data) {
  if (data && data.server && data.character && !setupDone) {
    try {
      await invoke('save_setup', { server: data.server, character: data.character });
      setupDone = true;
      setBadge('Setup saved', true);
    } catch {
      setBadge('Setup in game', true);
    }
  }
  if (!autoStarted) {
    autoStarted = true;
    try { await invoke('hide_bot'); } catch {}
    await smartAction('startQuest');
    setStatus('In game. Smart chain started.');
  }
}

el('startSetup').addEventListener('click', () => startBot(false));
el('setupAgain').addEventListener('click', () => startBot(true));
el('readySetup').addEventListener('click', () => smartAction('saveSetup'));
el('showBot').addEventListener('click', async () => {
  try { await invoke('show_bot'); setStatus('Game window shown.'); } catch (error) { setStatus(String(error)); }
});
el('hideBot').addEventListener('click', async () => {
  try { await invoke('hide_bot'); setStatus('Game window hidden.'); } catch (error) { setStatus(String(error)); }
});
el('refreshInfo').addEventListener('click', async () => {
  await smartAction('probe');
  await smartAction('recommend');
  await invoke('rescan_maps').catch(() => {});
});
el('resetBot').addEventListener('click', async () => {
  log('resetBot clicked');
  try {
    await invoke('reset_bot');
    botRunning = false;
    botStartedAt = null;
    lastTelemetryAt = null;
    autoStarted = false;
    staleShown = false;
    setStatus('Bot reset. Press Start / Play to run setup again.');
    refreshBotStatus();
  } catch (error) {
    setStatus(String(error));
  }
});

el('smartStart').addEventListener('click', () => smartAction('startQuest'));
el('smartStop').addEventListener('click', () => smartAction('stopQuest'));
el('smartRecommend').addEventListener('click', () => smartAction('recommend'));
el('smartLevel').addEventListener('click', () => smartAction('levelUp'));
el('smartSell').addEventListener('click', () => smartAction('sell'));
el('apiProbe').addEventListener('click', () => {
  smartOutput.textContent = 'Waiting for probe...';
  smartAction('probe');
  setTimeout(() => {
    if (smartOutput.textContent === 'Waiting for probe...') {
      smartOutput.textContent = 'No probe result. Tauri IPC is blocked for the game window.';
    }
  }, 2500);
});
el('smartFind').addEventListener('click', () => smartAction('find', smartItem.value.trim()));
el('clearData').addEventListener('click', async () => {
  try { await invoke('clear_game_data'); setStatus('Game data cleared.'); } catch (error) { setStatus(String(error)); }
});
el('pingServer').addEventListener('click', () => runDiagnostic('ping_host', 'Pinging game server'));
el('traceServer').addEventListener('click', () => runDiagnostic('trace_host', 'Tracing route'));
el('graphicsCheck').addEventListener('click', () => { diagOutput.textContent = graphicsCheck(); });
mapSearch.addEventListener('input', renderMaps);

if (!core || !events) {
  setStatus('Tauri API not available. Run the installed app.');
} else {
  events.listen('setup-state', (event) => {
    try {
      const data = JSON.parse(event.payload);
      step = data.step || step;
      log(`setup ${step}`);
      if (step === 'server') setStatus('Choose a server in the game window.');
      if (step === 'character') setStatus('Choose a character in the game window.');
      if (step === 'playing') afterGameEntry(data);
    } catch {}
  });
  events.listen('bot-telemetry', (event) => {
    try {
      const data = JSON.parse(event.payload);
      detailName.textContent = data.name || '-';
      detailLevel.textContent = data.level ? `Base ${data.level}` : '-';
      detailHp.textContent = data.hp || '-';
      detailSp.textContent = data.sp || '-';
      detailZone.textContent = data.zone || '-';
      detailClock.textContent = data.clock || '-';
      lastTelemetryAt = Date.now();
      updateDetails();
    } catch {}
  });
  events.listen('bot-maps', (event) => {
    try { botMaps = JSON.parse(event.payload); renderMaps(); } catch {}
  });
  events.listen('ncs-status', (event) => { smartOutput.textContent = event.payload; });
  events.listen('ncs-recommend', (event) => {
    try {
      const maps = JSON.parse(event.payload);
      smartOutput.textContent = maps.length
        ? maps.map((m) => `${m.name} · ${m.level} · route ${m.route}`).join('\n')
        : 'No safe map found.';
      renderSmartTargets(maps, 'map');
    } catch { smartOutput.textContent = 'Map result error.'; }
  });
  events.listen('ncs-find', (event) => {
    try {
      const data = JSON.parse(event.payload);
      const lines = [`${data.name} (${data.id})`];
      for (const source of data.sources) lines.push(`${source.monster} · ${source.mapName || source.map} · ${source.level}`);
      if (data.where && data.where.length) lines.push('', ...data.where);
      if (!data.sources.length) lines.push('No source found.');
      smartOutput.textContent = lines.join('\n');
      renderSmartTargets(data.sources, 'item');
    } catch { smartOutput.textContent = 'Item result error.'; }
  });
  events.listen('api-probe', (event) => {
    try {
      const data = JSON.parse(event.payload);
      smartOutput.textContent = Object.entries(data).map(([key, value]) => `${key}: ${value}`).join('\n');
    } catch {}
  });

  invoke('default_game_url').then((url) => { defaultUrl = url; }).catch(() => {});
  invoke('load_setup').then((setup) => {
    setupDone = !!setup;
    setBadge(setupDone ? 'Setup saved' : 'Setup needed', setupDone);
    setStatus(setupDone ? 'Ready. Press Start / Play to resume.' : 'First run: press Start / Play to set up server and character.');
  }).catch(() => {});
  invoke('proxy_warning').then((warning) => {
    if (warning) proxyWarning.textContent = warning;
  }).catch(() => {});
  refreshBotStatus();
  setInterval(refreshBotStatus, 2000);
  setInterval(updateDetails, 1000);
}
