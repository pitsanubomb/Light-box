const core = window.__TAURI__ && window.__TAURI__.core;
const invoke = (command, args) => core.invoke(command, args);

const urlInput = document.getElementById('url');
const form = document.getElementById('urlForm');
const presetList = document.getElementById('presetList');
const statusText = document.getElementById('status');
const autoFullscreen = document.getElementById('autoFullscreen');
const smallWindow = document.getElementById('smallWindow');

let presets = [];

function setStatus(message) {
  statusText.textContent = message || '';
}

function normalizeUrl(raw) {
  const value = String(raw || '').trim();
  if (!value) return null;
  const candidate = /^[a-zA-Z][a-zA-Z\d+.-]*:\/\//.test(value) ? value : `https://${value}`;
  try {
    const parsed = new URL(candidate);
    if (parsed.protocol !== 'http:' && parsed.protocol !== 'https:') return null;
    return parsed.href;
  } catch {
    return null;
  }
}

async function play(raw) {
  const url = normalizeUrl(raw);
  if (!url) {
    setStatus('Enter a valid http or https address.');
    return;
  }

  try {
    if (smallWindow.checked) {
      await invoke('set_window_size', { width: 1024, height: 640 });
    }
    if (autoFullscreen.checked) {
      await invoke('set_fullscreen', { value: true });
    }
    await invoke('open_url', { url });
  } catch (error) {
    setStatus(String(error));
  }
}

async function loadPresets() {
  try {
    presets = await invoke('read_presets');
    renderPresets();
  } catch (error) {
    setStatus(`Cannot read presets: ${error}`);
  }
}

async function savePresets() {
  await invoke('write_presets', { presets });
}

function renderPresets() {
  presetList.replaceChildren();

  presets.forEach((preset, index) => {
    const card = document.createElement('div');
    card.className = 'preset';

    const playButton = document.createElement('button');
    playButton.type = 'button';
    playButton.className = 'name';
    playButton.textContent = preset.name;
    playButton.title = preset.url;
    playButton.addEventListener('click', () => play(preset.url));

    const removeButton = document.createElement('button');
    removeButton.type = 'button';
    removeButton.className = 'remove';
    removeButton.textContent = '×';
    removeButton.title = `Remove ${preset.name}`;
    removeButton.addEventListener('click', async () => {
      presets.splice(index, 1);
      try {
        await savePresets();
        renderPresets();
      } catch (error) {
        presets.splice(index, 0, preset);
        setStatus(`Cannot save presets: ${error}`);
      }
    });

    card.append(playButton, removeButton);
    presetList.append(card);
  });

  if (presets.length === 0) {
    const empty = document.createElement('p');
    empty.textContent = 'No presets yet. Add one below.';
    presetList.append(empty);
  }
}

form.addEventListener('submit', (event) => {
  event.preventDefault();
  play(urlInput.value);
});

document.getElementById('addPreset').addEventListener('click', async () => {
  const name = window.prompt('Preset name');
  if (!name) return;
  const raw = window.prompt('Game URL');
  const url = normalizeUrl(raw);
  if (!url) {
    setStatus('Preset not added. Enter a valid http or https address.');
    return;
  }

  const next = [...presets, { name: name.trim(), url }];
  try {
    await invoke('write_presets', { presets: next });
    presets = next;
    renderPresets();
  } catch (error) {
    setStatus(`Cannot save presets: ${error}`);
  }
});

document.getElementById('clearData').addEventListener('click', async () => {
  try {
    await invoke('clear_game_data');
    setStatus('Game data cleared.');
  } catch (error) {
    setStatus(`Cannot clear data: ${error}`);
  }
});

document.getElementById('openPresets').addEventListener('click', async () => {
  try {
    const path = await invoke('presets_location');
    await invoke('open_presets_file');
    setStatus(`Presets file: ${path}. Edit, save, then replay.`);
  } catch (error) {
    setStatus(`Cannot open presets: ${error}`);
  }
});

const diagOutput = document.getElementById('diagOutput');
const proxyWarning = document.getElementById('proxyWarning');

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
  if (!gl) {
    return 'WebGL unavailable. The game may fail or render slowly.';
  }

  const debug = gl.getExtension('WEBGL_debug_renderer_info');
  const renderer = debug
    ? gl.getParameter(debug.UNMASKED_RENDERER_WEBGL)
    : gl.getParameter(gl.RENDERER);
  const vendor = debug
    ? gl.getParameter(debug.UNMASKED_VENDOR_WEBGL)
    : gl.getParameter(gl.VENDOR);
  const software = /swiftshader|basic render|software|llvmpipe/i.test(renderer || '');

  return [
    `Renderer: ${renderer}`,
    `Vendor: ${vendor}`,
    `Device pixel ratio: ${window.devicePixelRatio}`,
    `Screen: ${window.screen.width}x${window.screen.height}`,
    `Software rendering: ${software ? 'YES - expect lag' : 'No'}`,
  ].join('\n');
}

document.getElementById('pingServer').addEventListener('click', () => {
  runDiagnostic('ping_host', 'Pinging Night Camp server, 20 packets');
});

document.getElementById('traceServer').addEventListener('click', () => {
  runDiagnostic('trace_host', 'Tracing route');
});

document.getElementById('graphicsCheck').addEventListener('click', () => {
  diagOutput.textContent = graphicsCheck();
});

const botAck = document.getElementById('botAck');
const botStatus = document.getElementById('botStatus');
const mapSearch = document.getElementById('mapSearch');
const mapList = document.getElementById('mapList');
const mapCount = document.getElementById('mapCount');

const botDetails = document.getElementById('botDetails');
const detailName = document.getElementById('detailName');
const detailLevel = document.getElementById('detailLevel');
const detailHp = document.getElementById('detailHp');
const detailSp = document.getElementById('detailSp');
const detailZone = document.getElementById('detailZone');
const detailClock = document.getElementById('detailClock');
const detailElapsed = document.getElementById('detailElapsed');
const detailUpdate = document.getElementById('detailUpdate');
const detailError = document.getElementById('detailError');

let botMaps = [];
let botRunning = false;
let botStartedAt = null;
let lastTelemetryAt = null;

function formatElapsed() {
  if (!botStartedAt) return '0s';
  const seconds = Math.max(0, Math.floor((Date.now() - botStartedAt) / 1000));
  if (seconds < 60) return `${seconds}s`;
  const minutes = Math.floor(seconds / 60);
  return `${minutes}m ${seconds % 60}s`;
}

function updateBotView() {
  botDetails.hidden = !botRunning;
  detailElapsed.textContent = formatElapsed();

  const stale = botRunning && (!lastTelemetryAt || Date.now() - lastTelemetryAt > 10000);
  if (!botRunning) {
    botStatus.textContent = '';
    detailError.textContent = '';
  } else if (stale) {
    botStatus.textContent = 'Bot running, but no game update for 10 seconds. Possible stall.';
    detailError.textContent = 'No telemetry received recently.';
  } else {
    botStatus.textContent = 'Bot running hidden. Live details below.';
    detailError.textContent = '';
  }
  detailUpdate.textContent = lastTelemetryAt
    ? new Date(lastTelemetryAt).toLocaleTimeString()
    : '-';
}

function botGameUrl(raw) {
  const normalized = normalizeUrl(raw || presets[0].url);
  if (!normalized) return null;
  const parsed = new URL(normalized);
  parsed.searchParams.delete('bgrun');
  return parsed.href;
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
    empty.textContent = botMaps.length ? 'No map matches that search.' : 'Start the bot to load map data.';
    mapList.append(empty);
  }
}

async function refreshBotStatus() {
  try {
    botRunning = await invoke('bot_status');
    if (botRunning && !botStartedAt) botStartedAt = Date.now();
    if (!botRunning) {
      botStartedAt = null;
      lastTelemetryAt = null;
    }
    updateBotView();
  } catch {
    botRunning = false;
    updateBotView();
  }
}

document.getElementById('startBot').addEventListener('click', async () => {
  if (!botAck.checked) {
    botStatus.textContent = 'Confirm the warning first.';
    return;
  }
  const url = botGameUrl(urlInput.value);
  if (!url) {
    botStatus.textContent = 'Enter a valid game URL first.';
    return;
  }
  botStatus.textContent = 'Starting hidden bot...';
  try {
    await invoke('start_bot', { url });
    botRunning = true;
    botStartedAt = Date.now();
    lastTelemetryAt = null;
    updateBotView();
  } catch (error) {
    botStatus.textContent = String(error);
  }
});

document.getElementById('stopBot').addEventListener('click', async () => {
  try {
    await invoke('stop_bot');
    botRunning = false;
    botStartedAt = null;
    lastTelemetryAt = null;
    updateBotView();
  } catch (error) {
    botStatus.textContent = String(error);
  }
});

document.getElementById('rescanMaps').addEventListener('click', async () => {
  try {
    await invoke('rescan_maps');
    botStatus.textContent = 'Rescanning map data...';
  } catch (error) {
    botStatus.textContent = String(error);
  }
});

document.getElementById('showBot').addEventListener('click', async () => {
  try {
    await invoke('show_bot');
    botStatus.textContent = 'Game window shown. Click Hide to return to hidden mode.';
  } catch (error) {
    botStatus.textContent = String(error);
  }
});

document.getElementById('hideBot').addEventListener('click', async () => {
  try {
    await invoke('hide_bot');
    updateBotView();
  } catch (error) {
    botStatus.textContent = String(error);
  }
});

mapSearch.addEventListener('input', renderMaps);

const smartOutput = document.getElementById('smartOutput');
const smartTargets = document.getElementById('smartTargets');
const smartItem = document.getElementById('smartItem');

async function smartAction(action, arg = '') {
  try {
    await invoke('smart_call', { action, arg });
  } catch (error) {
    smartOutput.textContent = String(error);
  }
}

function renderSmartTargets(items, kind) {
  smartTargets.replaceChildren();
  for (const item of items) {
    const button = document.createElement('button');
    button.type = 'button';
    button.textContent = kind === 'map'
      ? `${item.name} · ${item.level}`
      : `${item.monster} → ${item.mapName || item.map}`;
    button.addEventListener('click', () => {
      const target = kind === 'map' ? { map: item.id } : { map: item.map };
      smartAction('hunt', JSON.stringify(target));
    });
    smartTargets.append(button);
  }
}

document.getElementById('smartStart').addEventListener('click', () => smartAction('startQuest'));
document.getElementById('smartStop').addEventListener('click', () => smartAction('stopQuest'));
document.getElementById('smartRecommend').addEventListener('click', () => smartAction('recommend'));
document.getElementById('smartLevel').addEventListener('click', () => smartAction('levelUp'));
document.getElementById('smartSell').addEventListener('click', () => smartAction('sell'));
document.getElementById('smartFind').addEventListener('click', () => smartAction('find', smartItem.value.trim()));

autoFullscreen.addEventListener('change', () => {
  localStorage.setItem('autoFullscreen', String(autoFullscreen.checked));
});

smallWindow.addEventListener('change', () => {
  localStorage.setItem('smallWindow', String(smallWindow.checked));
});

if (!core) {
  setStatus('Tauri API not available. Run the app with npm run dev.');
} else {
  autoFullscreen.checked = localStorage.getItem('autoFullscreen') !== 'false';
  smallWindow.checked = localStorage.getItem('smallWindow') === 'true';
  loadPresets();
  window.__TAURI__.event.listen('bot-maps', (event) => {
    try {
      botMaps = JSON.parse(event.payload);
      renderMaps();
    } catch {
      botStatus.textContent = 'Map data could not be read.';
    }
  });
  window.__TAURI__.event.listen('bot-telemetry', (event) => {
    try {
      const data = JSON.parse(event.payload);
      detailName.textContent = data.name || '-';
      detailLevel.textContent = data.level ? `Base ${data.level}` : '-';
      detailHp.textContent = data.hp || '-';
      detailSp.textContent = data.sp || '-';
      detailZone.textContent = data.zone || '-';
      detailClock.textContent = data.clock || '-';
      lastTelemetryAt = Date.now();
      updateBotView();
    } catch {
      detailError.textContent = 'Telemetry could not be read.';
    }
  });
  window.__TAURI__.event.listen('ncs-status', (event) => {
    smartOutput.textContent = event.payload;
  });
  window.__TAURI__.event.listen('ncs-recommend', (event) => {
    try {
      const maps = JSON.parse(event.payload);
      smartOutput.textContent = maps.length
        ? maps.map((m) => `${m.name} · ${m.level} · route ${m.route} · score ${m.score.toFixed(1)}`).join('\n')
        : 'No safe map found. Join the game and try again.';
      renderSmartTargets(maps, 'map');
    } catch {
      smartOutput.textContent = 'Map recommendation could not be read.';
    }
  });
  window.__TAURI__.event.listen('ncs-find', (event) => {
    try {
      const data = JSON.parse(event.payload);
      const lines = [`${data.name} (${data.id})`];
      for (const s of data.sources) lines.push(`${s.monster} · ${s.mapName || s.map} · ${s.level}`);
      if (data.where && data.where.length) lines.push('', ...data.where);
      if (!data.sources.length) lines.push('No drop source found in public game data.');
      smartOutput.textContent = lines.join('\n');
      renderSmartTargets(data.sources, 'item');
    } catch {
      smartOutput.textContent = 'Item result could not be read.';
    }
  });
  refreshBotStatus();
  setInterval(refreshBotStatus, 2000);
  setInterval(() => {
    if (botRunning) updateBotView();
  }, 1000);
  invoke('proxy_warning')
    .then((warning) => {
      if (warning) proxyWarning.textContent = warning;
    })
    .catch(() => {});
}
