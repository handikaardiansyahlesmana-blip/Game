import init, * as wasm from '../pkg/the-last-frequency.js';

const status = document.querySelector('#status');

// Unduh sambil menampilkan ukuran yang sudah masuk (berguna di jaringan lambat).
async function download() {
  const response = await fetch(new URL('../pkg/the-last-frequency_bg.wasm', import.meta.url));
  if (!response.ok) throw new Error('HTTP ' + response.status);
  if (!response.body) return response;
  let received = 0;
  const counter = new TransformStream({
    transform(chunk, controller) {
      received += chunk.byteLength;
      status.textContent = `Mengunduh game... ${(received / 1048576).toFixed(1)} MB`;
      controller.enqueue(chunk);
    },
    flush() { status.textContent = 'Menyiapkan grafis...'; },
  });
  return new Response(response.body.pipeThrough(counter), {
    headers: { 'Content-Type': 'application/wasm' },
  });
}

try {
  await init({ module_or_path: download() });
  window.ready(wasm);
} catch (error) {
  // winit memakai exception untuk menyerahkan kendali ke browser; itu normal.
  if (String(error).includes('Using exceptions for control flow')) window.ready(wasm);
  else status.textContent = 'Gagal memuat: ' + error;
}
