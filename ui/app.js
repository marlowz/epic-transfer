const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const state = { games: [], game: null, letter: null, drives: [], move: null };
const $ = (id) => document.getElementById(id);
const pad2 = (n) => String(n).padStart(2, '0');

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
  $('panel-title').textContent = game.name;
  $('folder').value = game.folderName;
  $('plan').textContent = t('chooseDrive');
  $('cancel').textContent = t('cancel');
  $('go').disabled = true;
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
    showPlanError(e);
  }
}

function showPlanError(e) {
  $('plan').innerHTML = `<div class="err">${esc(String(e))}</div>`;
  $('go').disabled = true;
}

$('folder').addEventListener('change', refreshPlan);
$('cancel').addEventListener('click', () => { $('panel').hidden = true; });

const isFinished = (m) => m.phase === 'done' || m.phase === 'error' || m.phase === 'cancelled';
const doneBytes = (m) => (m.phase === 'verify' ? m.verified : m.copied);
const movePct = (m) => (m.total ? Math.min(100, (doneBytes(m) / m.total) * 100) : 0);
const withoutEndPunct = (s) => s.replace(/[.!?！？。]+$/, '');

function moveEta(m) {
  const verifying = m.phase === 'verify';
  if (m.phase !== 'copy' && !verifying) return '--:--';
  const done = verifying ? m.verified : m.copied;
  const since = verifying ? m.verifyStarted : m.started;
  if (!done || !m.total) return '--:--';
  const seconds = Math.max(0, Math.round(((performance.now() - since) / 1000) * (m.total - done) / done));
  return `${pad2(Math.floor(seconds / 60))}:${pad2(seconds % 60)}`;
}

function moveTitle(m) {
  if (m.phase === 'done') return t('phraseDone');
  if (m.phase === 'error') return t('moveFailed');
  if (m.phase === 'cancelled') return t('cancelled');
  if (m.cancelling) return t('cancelling');
  const alt = Math.floor((performance.now() - m.started) / 15000) % 2 === 1;
  const pct = `${movePct(m).toFixed(1)}%`;
  const phrase = m.phase === 'verify'
    ? withoutEndPunct(t(alt ? 'phraseVerifyAlt' : 'phraseVerify'))
    : withoutEndPunct(t(alt ? 'phraseCopyAlt' : 'phraseCopy'));
  return `${phrase}. ${t('etaLabel', moveEta(m))} · ${pct}`;
}

function renderMoveResult() {
  const m = state.move;
  const box = $('result');
  if (m.phase === 'done') {
    const { leftoverSource, backupDir, verifySkipped } = m.result;
    const leftover = leftoverSource ? `<div class="warn-text">${t('moveLeftover', esc(leftoverSource))}</div>` : '';
    const skipped = verifySkipped ? `<div class="warn-text">${t('verifySkipped')}</div>` : '';
    box.innerHTML = `${leftover}${skipped}<div class="done">${t('moveDone')}</div>`
      + `<button class="backup-link" id="backup-link" type="button">${t('backupDir')}</button>`;
    $('backup-link').addEventListener('click', () => {
      invoke('plugin:opener|reveal_item_in_dir', { paths: [backupDir] });
    });
  } else if (m.phase === 'error') {
    box.innerHTML = `<div class="err">${esc(m.error)}</div>`;
  } else {
    box.innerHTML = '';
  }
  box.hidden = box.innerHTML === '';
}

function renderMove() {
  const m = state.move;
  const finished = isFinished(m);
  $('move-game').textContent = m.game.name;
  $('move-spin').classList.toggle('idle', finished);
  $('move-cancel').disabled = !finished && m.cancelling;
  $('move-cancel').textContent = finished ? t('close') : t('cancel');
  $('move-title').textContent = moveTitle(m);
  $('bar').style.width = `${movePct(m).toFixed(1)}%`;
  const counted = t('progressOf', fmtBytes(doneBytes(m)), fmtBytes(m.total));
  $('progress-text').textContent = m.phase === 'verify' ? `${t('verifyLabel')}: ${counted}` : counted;
  $('percent').textContent = `${movePct(m).toFixed(1)}%`;
  const canSkip = m.phase === 'verify' && !m.cancelling && !m.skipRequested;
  $('move-skip').hidden = !canSkip;
  $('move-skip').textContent = t('skipVerify');
  renderMoveResult();
}

async function runMove() {
  const game = state.game;
  const move = {
    game,
    total: game.sizeBytes,
    copied: 0,
    verified: 0,
    started: performance.now(),
    verifyStarted: 0,
    phase: 'copy',
    cancelling: false,
    skipRequested: false,
    result: null,
    error: null,
  };
  state.move = move;
  $('panel').hidden = true;
  $('move').hidden = false;
  renderMove();
  try {
    move.result = await invoke('start_move', {
      guid: game.guid,
      letter: state.letter,
      folderName: $('folder').value.trim(),
    });
    move.copied = move.total;
    if (!move.result.verifySkipped) move.verified = move.total;
    move.phase = 'done';
  } catch (e) {
    const text = String(e);
    move.phase = text.includes('отмен') ? 'cancelled' : 'error';
    move.error = text;
  }
  renderMove();
}

$('move-cancel').addEventListener('click', async () => {
  const m = state.move;
  if (isFinished(m)) {
    $('move').hidden = true;
    return;
  }
  m.cancelling = true;
  renderMove();
  await invoke('cancel_move');
});

$('move-skip').addEventListener('click', async () => {
  const m = state.move;
  if (m.phase !== 'verify' || m.skipRequested) return;
  m.skipRequested = true;
  renderMove();
  await invoke('skip_verify');
});

$('go').addEventListener('click', async () => {
  $('go').disabled = true;
  let running = [];
  try {
    running = await invoke('epic_running');
  } catch (e) {
    showPlanError(e);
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
    showPlanError(e);
    return;
  }
  await runMove();
});

listen('move-progress', (evt) => {
  const m = state.move;
  if (!m || m.phase !== 'copy') return;
  m.copied = evt.payload;
  if (m.total && m.copied >= m.total) {
    m.phase = 'verify';
    m.verifyStarted = performance.now();
  }
  renderMove();
});

listen('verify-progress', (evt) => {
  const m = state.move;
  if (!m || isFinished(m) || m.phase === 'done') return;
  if (m.phase === 'copy') {
    m.phase = 'verify';
    m.verifyStarted = performance.now();
  }
  m.verified = evt.payload;
  renderMove();
});

setInterval(() => {
  if (state.move && !isFinished(state.move)) renderMove();
}, 1000);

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
  $('cancel').textContent = t('cancel');
  if (state.move) renderMove();
  if (!state.game) return;
  renderDrives();
  if (state.letter) refreshPlan();
  else $('plan').textContent = t('chooseDrive');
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
