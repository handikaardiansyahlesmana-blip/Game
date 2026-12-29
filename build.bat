@echo off
rem Jalankan dari folder proyek di Windows.
rustup target add wasm32-unknown-unknown || goto :gagal
cargo build --release --target wasm32-unknown-unknown || goto :gagal
echo.
echo Jika wasm-bindgen belum ada atau versinya beda, lihat README.md
wasm-bindgen --target web --no-typescript --out-dir dist/pkg target/wasm32-unknown-unknown/release/the-last-frequency.wasm || goto :gagal
copy /y index.html dist\ >nul
xcopy /e /i /y web dist\web >nul
echo Selesai. Buka http://localhost:8080
python -m http.server 8080 --directory dist
goto :eof
:gagal
echo Build gagal. Salin pesan error di atas.
pause
