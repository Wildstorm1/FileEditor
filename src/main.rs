/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

mod ui;

use gpui::{ AppContext, QuitMode, WindowOptions };
use gpui_material::{ MaterialRoot, MaterialTheme };
use ui::MainShell;

fn main() {
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx| {
            gpui_material::init(MaterialTheme::default(), cx);

            MaterialRoot::open_window(
                WindowOptions::default(),
                cx,
                |_, cx| cx.new(|cx| MainShell::new(cx))
            ).unwrap();
        });
}
