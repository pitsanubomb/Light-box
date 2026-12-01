const core = window.__TAURI__ && window.__TAURI__.core;
const status = document.getElementById('status');

document.getElementById('play').addEventListener('click', async () => {
  if (!core) {
    status.textContent = 'Tauri API unavailable.';
    return;
  }
  status.textContent = 'Opening Night Camp...';
  try {
    await core.invoke('play_game');
    status.textContent = 'Game opened. Press Ctrl+L to return here.';
  } catch (error) {
    status.textContent = String(error);
  }
});
