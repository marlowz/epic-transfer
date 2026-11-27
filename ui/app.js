const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const state = { games: [], game: null, letter: null, drives: [], result: null, moving: false };
const $ = (id) => document.getElementById(id);

const fmtGB = (bytes) => (bytes / 1e9).toFixed(1) + ' GB';
const esc = (s) => s.replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));

function gradientFor(i) {
  return 'a' + ((i % 8) + 1);
}

function renderGames() {
  $('grid').innerHTML = state.games.map((g, i) => {
    const ok = g.status === 'ok';
    const sub = ok ? g.installDir : t(g.status === 'incomplete' ? 'statusIncomplete' : 'statusMissing');
    const cover = g.coverUrl
      ? `<img src="${esc(g.coverUrl)}" alt="" loading="lazy" referrerpolicy="no-referrer" onerror="this.remove()">`
      : '';
    return `<div class="cell"><div class="flash"></div>
      <div class="game${ok ? '' : ' disabled'}" data-guid="${esc(g.guid)}">
        <div class="art ${gradientFor(i)}">${cover}</div>
        <span class="size">${fmtGB(g.sizeBytes)}</span>
        <div class="info"><strong>${esc(g.name)}</strong><span>${esc(sub)}</span></div>
        <b class="arrow">→</b>
      </div></div>`;
  }).join('');
  document.querySelectorAll('.game:not(.disabled)').forEach((el) => {
    el.addEventListener('click', () => openPanel(state.games.find((g) => g.guid === el.dataset.guid)));
  });
  $('hero-sub').textContent = t('heroCount', state.games.length);
}

async function openPanel(game) {
  state.game = game;
  state.letter = null;
  state.result = null;
  $('panel-title').textContent = game.name;
  $('folder').value = game.folderName;
  $('plan').textContent = t('chooseDrive');
  $('cancel').textContent = t('cancel');
  $('go').disabled = true;
  $('progress').hidden = true;
  $('result').hidden = true;
  $('panel').hidden = false;
  state.drives = await invoke('list_drives');
  renderDrives();
}

function renderDrives() {
  if (!state.game) return;
  $('drives').innerHTML = state.drives.map((d) => {
    const current = state.game.installDir.toUpperCase().startsWith(d.letter + ':');
    return `<button class="drive-btn${d.letter === state.letter ? ' sel' : ''}" data-letter="${d.letter}" ${current ? 'disabled' : ''}>
      <span>${d.letter}:</span><span>${t('freeOf', fmtGB(d.freeBytes), fmtGB(d.totalBytes))}${current ? ' · ' + t('alreadyHere') : ''}</span>
    </button>`;
  }).join('');
  document.querySelectorAll('.drive-btn:not([disabled])').forEach((b) => {
    b.addEventListener('click', () => selectDrive(b.dataset.letter));
  });
}

async function selectDrive(letter) {
  state.letter = letter;
  renderDrives();
  await refreshPlan();
}

async function refreshPlan() {
  if (!state.letter) return;
  const folder = $('folder').value.trim();
  try {
    const p = await invoke('plan_move', { guid: state.game.guid, letter: state.letter, folderName: folder });
    const err = p.error ? `<div class="err">${esc(p.error)}</div>` : '';
    $('plan').innerHTML = `${t('from')} ${esc(p.sourceDir)}<br>${t('to')} ${esc(p.targetDir)}<br>`
      + `${t('needed')} ${fmtGB(p.requiredBytes)}, ${t('freeShort')} ${fmtGB(p.freeBytes)}${err}`;
    $('go').disabled = !!p.error;
  } catch (e) {
    $('plan').innerHTML = `<div class="err">${esc(String(e))}</div>`;
    $('go').disabled = true;
  }
}

$('folder').addEventListener('change', refreshPlan);
$('cancel').addEventListener('click', () => { $('panel').hidden = true; });

const BUSY_PHRASES = ['phrase0', 'phrase1', 'phrase2'];
let busyTimer = null;

function startBusy() {
  let i = 0;
  $('busy-text').textContent = t(BUSY_PHRASES[0]);
  $('busy').hidden = false;
  busyTimer = setInterval(() => {
    i = (i + 1) % BUSY_PHRASES.length;
    $('busy-text').textContent = t(BUSY_PHRASES[i]);
  }, 2800);
}

function stopBusy() {
  clearInterval(busyTimer);
  $('busy').hidden = true;
}

async function runMove() {
  $('go').disabled = true;
  $('progress').hidden = false;
  $('bar').style.width = '0%';
  $('progress-text').textContent = '';
  $('result').hidden = true;
  startBusy();
  try {
    const r = await invoke('start_move', {
      guid: state.game.guid,
      letter: state.letter,
      folderName: $('folder').value.trim(),
    });
    state.result = { ok: true, r };
    $('progress-text').textContent = t('done');
    $('bar').style.width = '100%';
  } catch (e) {
    state.result = { ok: false, error: String(e) };
    $('progress').hidden = true;
  } finally {
    stopBusy();
  }
  renderResult();
  $('cancel').textContent = t('close');
}

$('go').addEventListener('click', async () => {
  $('go').disabled = true;
  let running = [];
  try {
    running = await invoke('epic_running');
  } catch (e) {
    state.result = { ok: false, error: String(e) };
    renderResult();
    $('go').disabled = false;
    return;
  }
  if (running.length) {
    $('epic').hidden = false;
    $('go').disabled = false;
    return;
  }
  await runMove();
});

$('epic-no').addEventListener('click', () => {
  $('epic').hidden = true;
  $('go').disabled = false;
});

$('epic-yes').addEventListener('click', async () => {
  $('epic').hidden = true;
  try {
    await invoke('close_epic');
  } catch (e) {
    state.result = { ok: false, error: String(e) };
    renderResult();
    $('go').disabled = false;
    return;
  }
  await runMove();
});

function renderResult() {
  if (!state.result) return;
  if (!state.result.ok) {
    $('result').innerHTML = `<div class="err">${t('moveFailed')} ${esc(state.result.error)}</div>`;
  } else {
    const { r } = state.result;
    const leftover = r.leftoverSource
      ? `<div class="warn-text">${t('moveLeftover', esc(r.leftoverSource))}</div>`
      : '';
    $('result').innerHTML = `<div class="done-wrap">${leftover}`
      + `<button class="done-btn" type="button" tabindex="-1">${t('moveDone')}</button>`
      + `<button class="backup-link" id="backup-link" type="button">${t('backupDir')}</button></div>`;
    $('backup-link').addEventListener('click', () => {
      invoke('plugin:opener|reveal_item_in_dir', { paths: [r.backupDir] });
    });
  }
  $('result').hidden = false;
}

listen('move-progress', (evt) => {
  const total = state.game ? state.game.sizeBytes : 0;
  const pct = total ? Math.min(100, (evt.payload / total) * 100) : 0;
  $('bar').style.width = pct.toFixed(1) + '%';
  $('progress-text').textContent = t('progressOf', fmtGB(evt.payload), fmtGB(total));
});

function renderLanguageMenu() {
  const current = getLanguage();
  $('lang-menu').innerHTML = LANGUAGES.map((l) =>
    `<button data-code="${l.code}" class="${l.code === current ? 'on' : ''}">${esc(l.name)}</button>`
  ).join('');
  $('lang-menu').querySelectorAll('button').forEach((b) => {
    b.addEventListener('click', () => {
      setLanguage(b.dataset.code);
      $('lang-menu').hidden = true;
      $('lang-btn').setAttribute('aria-expanded', 'false');
    });
  });
}

$('lang-btn').addEventListener('click', (e) => {
  e.stopPropagation();
  const menu = $('lang-menu');
  menu.hidden = !menu.hidden;
  $('lang-btn').setAttribute('aria-expanded', String(!menu.hidden));
});
document.addEventListener('click', () => { $('lang-menu').hidden = true; });

window.addEventListener('languagechange', () => {
  updateLanguageButton();
  renderLanguageMenu();
  renderGames();
  $('cancel').textContent = state.result ? t('close') : t('cancel');
  if (!state.game) return;
  renderDrives();
  renderResult();
  if (!state.letter) $('plan').textContent = t('chooseDrive');
});

function updateLanguageButton() {
  $('lang-btn').textContent = LANGUAGES.find((l) => l.code === getLanguage()).name;
}

updateLanguageButton();
renderLanguageMenu();

invoke('list_games')
  .then((games) => { state.games = games; renderGames(); })
  .catch((e) => {
    $('grid').innerHTML = `<div class="err">${esc(String(e))}</div>`;
  })
  .finally(() => { $('loader').hidden = true; });

document.querySelectorAll('a[data-external]').forEach((a) => {
  a.addEventListener('click', (e) => {
    e.preventDefault();
    invoke('plugin:opener|open_url', { url: a.href });
  });
});
