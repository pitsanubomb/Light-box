const core = window.__TAURI__ && window.__TAURI__.core;
const invoke = (command, args) => core.invoke(command, args);

const urlInput = document.getElementById('url');
const form = document.getElementById('urlForm');
const presetList = document.getElementById('presetList');
const statusText = document.getElementById('status');
const autoFullscreen = document.getElementById('autoFullscreen');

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

autoFullscreen.addEventListener('change', () => {
  localStorage.setItem('autoFullscreen', String(autoFullscreen.checked));
});

if (!core) {
  setStatus('Tauri API not available. Run the app with npm run dev.');
} else {
  autoFullscreen.checked = localStorage.getItem('autoFullscreen') !== 'false';
  loadPresets();
}
