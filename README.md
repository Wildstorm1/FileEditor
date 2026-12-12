Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved

# Guide
Run cargo run --release to run the desktop application locally

For WASM:
rustup toolchain install nightly
rustup target add wasm32-unknown-unknown --toolchain nightly
cargo +nightly build --target wasm32-unknown-unknown