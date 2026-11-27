const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const STATUS_TEXT = {
  incomplete: 'неполная установка',
  missingFolder: 'папка не найдена',
};

const state = { game: null, letter: null, drives: [] };
const $ = (id) => document.getElementById(id);

const fmtGB = (bytes) => (bytes / 1e9).toFixed(1) + ' GB';
const esc = (s) => s.replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));

function gradientFor(i) {
  return 'a' + ((i % 8) + 1);
}

function renderGames(games) {
  $('grid').innerHTML = games.map((g, i) => {
    const ok = g.status === 'ok';
    const sub = ok ? g.installDir : STATUS_TEXT[g.status];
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
    el.addEventListener('click', () => openPanel(games.find((g) => g.guid === el.dataset.guid)));
  });
  $('hero-sub').textContent = `Найдено ${games.length} установленных игр`;
}

async function openPanel(game) {
  state.game = game;
  state.letter = null;
  $('panel-title').textContent = game.name;
  $('folder').value = game.folderName;
  $('plan').textContent = 'Выберите диск';
  $('go').disabled = true;
  $('progress').hidden = true;
  $('result').hidden = true;
  $('panel').hidden = false;
  state.drives = await invoke('list_drives');
  $('drives').innerHTML = state.drives.map((d) => {
    const current = game.installDir.toUpperCase().startsWith(d.letter + ':');
    return `<button class="drive-btn" data-letter="${d.letter}" ${current ? 'disabled' : ''}>
      <span>${d.letter}:</span><span>${fmtGB(d.freeBytes)} свободно из ${fmtGB(d.totalBytes)}${current ? ' · здесь уже есть' : ''}</span>
    </button>`;
  }).join('');
  document.querySelectorAll('.drive-btn:not([disabled])').forEach((b) => {
    b.addEventListener('click', () => selectDrive(b.dataset.letter));
  });
}

async function selectDrive(letter) {
  state.letter = letter;
  document.querySelectorAll('.drive-btn').forEach((b) => b.classList.toggle('sel', b.dataset.letter === letter));
  await refreshPlan();
}

async function refreshPlan() {
  if (!state.letter) return;
  const folder = $('folder').value.trim();
  try {
    const p = await invoke('plan_move', { guid: state.game.guid, letter: state.letter, folderName: folder });
    const err = p.error ? `<div class="err">${esc(p.error)}</div>` : '';
    $('plan').innerHTML = `Откуда: ${esc(p.sourceDir)}<br>Куда: ${esc(p.targetDir)}<br>`
      + `Нужно места: ${fmtGB(p.requiredBytes)}, свободно: ${fmtGB(p.freeBytes)}${err}`;
    $('go').disabled = !!p.error;
  } catch (e) {
    $('plan').innerHTML = `<div class="err">${esc(String(e))}</div>`;
    $('go').disabled = true;
  }
}

$('folder').addEventListener('change', refreshPlan);
$('cancel').addEventListener('click', () => { $('panel').hidden = true; });

$('go').addEventListener('click', async () => {
  $('go').disabled = true;
  $('progress').hidden = false;
  $('result').hidden = true;
  try {
    const r = await invoke('start_move', {
      guid: state.game.guid,
      letter: state.letter,
      folderName: $('folder').value.trim(),
    });
    $('progress-text').textContent = 'Готово';
    $('bar').style.width = '100%';
    const leftover = r.leftoverSource
      ? `Перенос выполнен. Остались файлы в старой папке: ${esc(r.leftoverSource)}. Удалите вручную.`
      : 'Перенос выполнен. Игра работает с нового места.';
    $('result').innerHTML = `${leftover}<br>Резервная копия манифестов: ${esc(r.backupDir)}`;
  } catch (e) {
    $('result').innerHTML = `<div class="err">Перенос не выполнен: ${esc(String(e))}</div>`;
  }
  $('result').hidden = false;
  $('cancel').textContent = 'Закрыть';
});

listen('move-progress', (evt) => {
  const total = state.game ? state.game.sizeBytes : 0;
  const pct = total ? Math.min(100, (evt.payload / total) * 100) : 0;
  $('bar').style.width = pct.toFixed(1) + '%';
  $('progress-text').textContent = `${fmtGB(evt.payload)} из ${fmtGB(total)}`;
});

invoke('list_games')
  .then(renderGames)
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
