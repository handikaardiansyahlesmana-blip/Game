import init, * as wasm from '../pkg/the-last-frequency.js';

const status = document.querySelector('#status');
try {
  await init();
  window.ready(wasm);
} catch (error) {
  // winit memakai exception untuk menyerahkan kendali ke browser; itu normal.
  if (String(error).includes("Using exceptions for control flow")) window.ready(wasm);
  else status.textContent = 'Gagal memuat: ' + error;
}
