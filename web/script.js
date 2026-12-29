'use strict';
// Simpan semua AudioContext agar bisa di-resume saat disentuh (penting di iOS).
const contexts = [];
const NativeAudio = window.AudioContext || window.webkitAudioContext;
if (NativeAudio) {
  window.AudioContext = class extends NativeAudio {
    constructor(...args) { super(...args); contexts.push(this); }
  };
}
const unlock = () => contexts.forEach(c => c.state === 'suspended' && c.resume());
['touchend', 'pointerup', 'keydown'].forEach(e => addEventListener(e, unlock));

const $ = s => document.querySelector(s);
const $$ = s => document.querySelectorAll(s);
const SAVE = 'tlf-save', PREF = 'tlf-settings';
const store = {
  get(k) { try { return localStorage.getItem(k); } catch { return null; } },
  set(k, v) { try { localStorage.setItem(k, v); } catch { /* mode privat */ } },
};
let api = null, playing = false, screen = 'loading', returnTo = 'main';
let subtitleTimer = 0, running = false;
const keys = new Set();
const stick = { id: null, x: 0, y: 0, cx: 0, cy: 0 };
const look = { id: null, x: 0, y: 0 };

function send(text) { if (api) api.command(text); }

// Tinggi render per preset. Canvas dirender kecil lalu diperbesar dengan CSS.
function resize() {
  const target = [480, 600, 720, 1080][$('#quality').value];
  const k = Math.min(1, target / (innerHeight * devicePixelRatio));
  Object.assign($('#stage').style, {
    width: innerWidth * k + 'px', height: innerHeight * k + 'px', transform: `scale(${1 / k})`,
  });
}

function show(name) {
  screen = name;
  $$('#overlay section').forEach(s => { s.hidden = s.id !== name; });
  $('#overlay').classList.toggle('off', !name);
  send('pause:' + (name ? 1 : 0));
  if (name) {
    keys.clear();
    stick.id = look.id = null;
    stick.x = stick.y = 0;
    move();
    if (document.pointerLockElement) document.exitPointerLock();
  }
}

function move() {
  if (!api) return;
  const key = (a, b) => (keys.has(a) || keys.has(b) ? 1 : 0);
  const x = stick.x + key('KeyD', 'ArrowRight') - key('KeyA', 'ArrowLeft');
  const y = stick.y + key('KeyW', 'ArrowUp') - key('KeyS', 'ArrowDown');
  api.set_move(x, y, running || keys.has('ShiftLeft') || keys.has('ShiftRight'));
}

window.gameEvent = (kind, data) => {
  if (kind === 'prompt') $('#prompt').textContent = data;
  if (kind === 'battery') $('#battery span').textContent = data + '%';
  if (kind === 'status') {
    const [objective, items] = data.split('|');
    $('#objective').textContent = objective;
    $('#bag').dataset.items = items;
  }
  if (kind === 'subtitle' && $('#subs').checked) {
    $('#subtitle').textContent = data;
    clearTimeout(subtitleTimer);
    subtitleTimer = setTimeout(() => { $('#subtitle').textContent = ''; }, 5000);
  }
  if (kind === 'document') { $('#document p').textContent = data; show('document'); }
  if (kind === 'radio') show('radio');
  if (kind === 'keypad') { $('#keypad input').value = ''; show('keypad'); }
  if (kind === 'ending') show('ending');
  if (kind === 'checkpoint') send('save');
  if (kind === 'save') store.set(SAVE, data);
};

function start(save) {
  playing = true;
  $('#hud').hidden = false;
  show(null);
  if (save) send('load:' + save);
  send('start');
  if (matchMedia('(pointer: fine)').matches) $('#game').requestPointerLock();
  else document.documentElement.requestFullscreen?.().catch(() => {});
}

function settings() {
  const ids = ['quality', 'volume', 'brightness', 'sensitivity', 'bob'];
  ids.forEach(id => send(`${id}:${$('#' + id).value}`));
  $('#touch').style.setProperty('--s', $('#size').value);
  resize();
  const all = {};
  [...ids, 'size'].forEach(id => { all[id] = $('#' + id).value; });
  all.subs = $('#subs').checked;
  store.set(PREF, JSON.stringify(all));
}

function inventory() {
  $('#document p').textContent = 'TAS\n\n' + ($('#bag').dataset.items || 'Kosong').split(', ').join('\n');
  show('document');
}

window.ready = wasm => {
  api = wasm;
  try {
    const saved = JSON.parse(store.get(PREF) || '{}');
    for (const [id, v] of Object.entries(saved)) {
      if (id === 'subs') $('#subs').checked = v; else $('#' + id).value = v;
    }
  } catch { /* pengaturan rusak, pakai bawaan */ }
  settings();
  $('#continue').disabled = !store.get(SAVE);
  show('main');
};

$('#new').onclick = () => start(null);
$('#continue').onclick = () => start(store.get(SAVE));
$$('[data-go]').forEach(b => {
  b.onclick = () => {
    if (b.dataset.go === 'settings') returnTo = screen;
    show(b.dataset.go);
  };
});
$('#back').onclick = () => show(returnTo);
$$('[data-close]').forEach(b => { b.onclick = () => show(null); });
$$('[data-reload]').forEach(b => { b.onclick = () => location.reload(); });
$$('#settings input, #settings select').forEach(i => { i.oninput = settings; });
$('#radio input').oninput = e => { $('#radio output').textContent = Number(e.target.value).toFixed(1); };
$('#tune').onclick = () => { send('radio:' + Number($('#radio input').value).toFixed(1)); show(null); };
$('#enter').onclick = () => { send('code:' + $('#keypad input').value); show(null); };
$$('[data-cmd]').forEach(b => {
  b.addEventListener('pointerdown', e => { e.stopPropagation(); send(b.dataset.cmd); });
});
$('#run').addEventListener('pointerdown', e => {
  e.stopPropagation();
  running = !running;
  $('#run').classList.toggle('on', running);
  move();
});
$('#bag').onclick = inventory;
$('#pause').onclick = () => show('paused');

addEventListener('keydown', e => {
  if (!playing) return;
  if (e.code === 'Tab') e.preventDefault();
  if (screen) {
    if (e.code === 'Escape' || (e.code === 'Tab' && screen === 'document')) show(null);
    return;
  }
  if (e.code === 'Escape') return show('paused');
  if (e.code === 'Tab') return inventory();
  if (!e.repeat && e.code === 'KeyE') send('interact');
  if (!e.repeat && e.code === 'KeyF') send('flashlight');
  keys.add(e.code);
  move();
});
addEventListener('keyup', e => { keys.delete(e.code); move(); });
addEventListener('mousemove', e => {
  if (document.pointerLockElement && api) api.add_look(e.movementX, e.movementY);
});
$('#hud').addEventListener('click', e => {
  if (e.pointerType === 'mouse' && e.target.tagName !== 'BUTTON') $('#game').requestPointerLock();
});

// Sentuh: separuh kiri = joystick, separuh kanan = arah pandang.
$('#hud').addEventListener('pointerdown', e => {
  if (e.pointerType === 'mouse' || e.target.tagName === 'BUTTON') return;
  if (e.clientX < innerWidth / 2 && stick.id === null) {
    Object.assign(stick, { id: e.pointerId, cx: e.clientX, cy: e.clientY });
  } else if (look.id === null) {
    Object.assign(look, { id: e.pointerId, x: e.clientX, y: e.clientY });
  }
});
addEventListener('pointermove', e => {
  if (e.pointerId === stick.id) {
    const dx = (e.clientX - stick.cx) / 50, dy = (e.clientY - stick.cy) / 50;
    const n = Math.max(1, Math.hypot(dx, dy));
    stick.x = dx / n;
    stick.y = -dy / n;
    $('#stick i').style.transform = `translate(${stick.x * 45}px, ${-stick.y * 45}px)`;
    move();
  } else if (e.pointerId === look.id && api) {
    api.add_look((e.clientX - look.x) * 1.6, (e.clientY - look.y) * 1.6);
    look.x = e.clientX;
    look.y = e.clientY;
  }
});
['pointerup', 'pointercancel'].forEach(type => addEventListener(type, e => {
  if (e.pointerId === stick.id) {
    stick.id = null;
    stick.x = stick.y = 0;
    $('#stick i').style.transform = '';
    move();
  }
  if (e.pointerId === look.id) look.id = null;
}));
addEventListener('resize', resize);
document.addEventListener('visibilitychange', () => {
  if (document.hidden && playing && !screen) show('paused');
});
resize();
