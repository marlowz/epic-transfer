const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const state = { games: [], game: null, letter: null, drives: [], result: null, moving: false };
const $ = (id) => document.getElementById(id);

const fmtBytes = (bytes) => {
  const units = ['B', 'KB', 'MB', 'GB', 'TB', 'PB'];
  let i = 0;
  while (i < units.length - 1 && Math.abs(bytes) >= 1024 ** (i + 1)) i++;
  const value = bytes / 1024 ** i;
  return `${value >= 10 || i === 0 ? value.toFixed(0) : value.toFixed(1)} ${units[i]}`;
};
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
        <span class="size">${fmtBytes(g.sizeBytes)}</span>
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
  const required = state.game.sizeBytes * 1.05 + 2 ** 30;
  $('drives').innerHTML = state.drives.map((d) => {
    const current = state.game.installDir.toUpperCase().startsWith(d.letter + ':');
    const full = d.freeBytes < required;
    const cls = `${d.letter === state.letter ? ' sel' : ''}${full ? ' full' : ''}`;
    return `<button class="drive-btn${cls}" data-letter="${d.letter}" ${current ? 'disabled' : ''}>
      <span>${d.letter}:</span><span>${t('freeOf', fmtBytes(d.freeBytes), fmtBytes(d.totalBytes))}${current ? ' · ' + t('alreadyHere') : ''}</span>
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
    const drive = state.drives.find((d) => d.letter === state.letter);
    const short = p.freeBytes < p.requiredBytes;
    const err = short
      ? `<div class="err">${t('notEnoughSpace', fmtBytes(drive.totalBytes - drive.freeBytes), fmtBytes(p.requiredBytes))}</div>`
      : p.error ? `<div class="err">${esc(p.error)}</div>` : '';
    $('plan').innerHTML = `${t('from')} ${esc(p.sourceDir)}<br>${t('to')} ${esc(p.targetDir)}<br>`
      + `${t('needed')} ${fmtBytes(p.requiredBytes)}, ${t('freeShort')} ${fmtBytes(p.freeBytes)}${err}`;
    $('go').disabled = !!p.error;
  } catch (e) {
    $('plan').innerHTML = `<div class="err">${esc(String(e))}</div>`;
    $('go').disabled = true;
  }
}

$('folder').addEventListener('change', refreshPlan);
$('cancel').addEventListener('click', () => { $('panel').hidden = true; });


async function runMove() {
  $('go').disabled = true;
  try {
    await invoke('open_progress', {
      guid: state.game.guid,
      letter: state.letter,
      folderName: $('folder').value.trim(),
    });
    $('panel').hidden = true;
  } catch (e) {
    state.result = { ok: false, error: String(e) };
    renderResult();
    $('go').disabled = false;
  }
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
  $('progress-text').textContent = t('progressOf', fmtBytes(evt.payload), fmtBytes(total));
  if (total && evt.payload >= total) $('progress-text').textContent += ` · 100.0%`;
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
