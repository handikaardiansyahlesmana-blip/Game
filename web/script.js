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
function buzz(pattern) { if ($('#vibrate').checked) navigator.vibrate?.(pattern); }

// Petunjuk singkat, hanya untuk pemain baru.
function tutorial() {
  const touch = !matchMedia('(pointer: fine)').matches;
  const steps = touch
    ? ['Geser sisi kiri untuk berjalan, sisi kanan untuk melihat.',
      'Tombol Aksi menyala jika ada benda yang bisa dipakai.',
      'Tombol Senter menyalakan cahaya. Hemat baterainya.']
    : ['WASD untuk berjalan, mouse untuk melihat, Shift untuk lari.',
      'Tekan E pada benda yang menampilkan petunjuk.',
      'Tekan F untuk senter, Tab untuk tas.'];
  let i = 0;
  const next = () => {
    $('#hint').hidden = i >= steps.length;
    if (i < steps.length) {
      $('#hint').textContent = steps[i++];
      setTimeout(next, 4500);
    }
  };
  next();
}

// Penghitung FPS (Bevy berjalan mengikuti requestAnimationFrame).
let frames = 0, since = performance.now();
function countFrame(now) {
  frames++;
  if (now - since >= 1000) {
    $('#fps').textContent = Math.round(frames * 1000 / (now - since)) + ' FPS';
    frames = 0;
    since = now;
  }
  requestAnimationFrame(countFrame);
}
requestAnimationFrame(countFrame);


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
  if (kind === 'prompt') {
    $('#prompt').textContent = data;
    $('#touch .b1').classList.toggle('ready', data !== '');
  }
  if (kind === 'battery') $('#battery span').textContent = data + '%';
  if (kind === 'status') {
    const [objective, items] = data.split('|');
    if ($('#objective').textContent !== objective) {
      $('#objective').animate([{ color: '#ffe9a0' }, { color: '#cfd6cc' }], 3000);
    }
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
  if (kind === 'danger') {
    $('#danger').style.opacity = data / 100;
    if (data === '100') buzz(120);
  }
  if (kind === 'caught') {
    buzz([200, 80, 300]);
    $('#danger').style.opacity = 0;
    $('#blackout').animate([{ opacity: 1 }, { opacity: 1, offset: 0.6 }, { opacity: 0 }], 2500);
    $('#subtitle').textContent = 'Ia menemukanmu... lalu kamu terbangun di lobby.';
    clearTimeout(subtitleTimer);
    subtitleTimer = setTimeout(() => { $('#subtitle').textContent = ''; }, 5000);
  }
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
  else {
    document.documentElement.requestFullscreen?.()
      .then(() => screenLock())
      .catch(() => {});
  }
  if (!save) tutorial();
}

function screenLock() {
  return window.screen.orientation?.lock?.('landscape');
}

function settings() {
  const ids = ['quality', 'volume', 'brightness', 'sensitivity', 'bob'];
  ids.forEach(id => send(`${id}:${$('#' + id).value}`));
  $('#touch').style.setProperty('--s', $('#size').value);
  resize();
  const all = {};
  [...ids, 'size'].forEach(id => { all[id] = $('#' + id).value; });
  ['subs', 'vibrate', 'showfps'].forEach(id => { all[id] = $('#' + id).checked; });
  $('#fps').hidden = !all.showfps;
  store.set(PREF, JSON.stringify(all));
}

function inventory() {
  $('#document p').textContent = 'TAS\n\n' + ($('#bag').dataset.items || 'Kosong').split(', ').join('\n');
  show('document');
}

window.ready = wasm => {
  api = wasm;
  // HP mulai dari Low jika belum pernah mengatur grafis
  if (!matchMedia('(pointer: fine)').matches) $('#quality').value = '0';
  try {
    const saved = JSON.parse(store.get(PREF) || '{}');
    for (const [id, v] of Object.entries(saved)) {
      const input = $('#' + id);
      if (!input) continue;
      if (input.type === 'checkbox') input.checked = v; else input.value = v;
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
    const half = $('#stick').offsetWidth / 2;
    Object.assign($('#stick').style, {
      left: e.clientX - half + 'px', top: e.clientY - half + 'px', bottom: 'auto',
    });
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
    Object.assign($('#stick').style, { left: '', top: '', bottom: '' });
    move();
  }
  if (e.pointerId === look.id) look.id = null;
}));
addEventListener('resize', resize);
document.addEventListener('visibilitychange', () => {
  if (document.hidden && playing && !screen) show('paused');
});
resize();
