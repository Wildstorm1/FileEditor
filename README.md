Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved

# Guide
Run cargo run --release to run the desktop application locally

For WASM:
one-time:
rustup toolchain install nightly
rustup target add wasm32-unknown-unknown --toolchain nightly

every time:
cargo +nightly build --lib --target wasm32-unknown-unknown --release
wasm-bindgen --target web --out-dir ./pkg file_editor.wasm