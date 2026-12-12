/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

mod ui;
mod pdfs;

use gpui_kit::{ application, init, open_window, AppContext, WindowOptions };
use gpui_kit::assets::{ AllAssets };
use gpui_kit::component::{ Theme, ThemeMode };
use ui::MainShell;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

pub fn start_app() {
    #[cfg(not(target_family = "wasm"))]
    let assets = AllAssets;

    #[cfg(target_family = "wasm")]
    let assets = AllAssets::new("https://example.com");

    #[cfg(target_arch = "wasm32")]
    gpui_kit::platform::web_init();

    application()
        .with_assets(assets)
        .run(|cx| {
            init(cx);

            Theme::change(ThemeMode::Dark, None, cx);

            open_window(
                WindowOptions::default(),
                cx,
                |_, cx| { cx.new(|cx| MainShell::new(cx)) }
            ).detach();
        });
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn run() {
    start_app();
}