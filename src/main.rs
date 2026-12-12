/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

mod ui;
mod pdfs;

use gpui_kit::{ application, init, open_window, AppContext, WindowOptions };
use gpui_kit::assets::{ AllAssets };
use gpui_kit::component::{ Theme, ThemeMode };
use ui::MainShell;

fn main() {
    application()
        .with_assets(AllAssets)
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
