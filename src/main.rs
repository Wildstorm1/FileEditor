/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

mod hello;
mod goodbye;
mod navigation;

use gpui::{
    QuitMode, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, WindowOptions, div, rgb
};
use gpui_material::{ MaterialRoot, MaterialTheme };
use crate::hello::HelloPage;
use crate::goodbye::GoodbyePage;
use crate::navigation::Navigation;

pub struct MainShell {}

impl MainShell {
    pub fn new() -> Self {
        Self {}
    }
}

impl Render for MainShell {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let navigation = cx.new(|cx| Navigation::new(cx));
        let hello_view = cx.new(|_cx| HelloPage::new("World".to_owned()));
        let goodbye_view = cx.new(|_cx| GoodbyePage::new("You".to_owned()));

        div()
            .flex()
            .flex_row()
            .size_full()
            .child(navigation)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .size_full()
                    .child(hello_view)
                    .child(goodbye_view)
            )
    }
}

fn main() {
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx| {
            gpui_material::init(MaterialTheme::default(), cx);

            MaterialRoot::open_window(
                WindowOptions::default(),
                cx,
                |_, cx| cx.new(|_| MainShell::new())
            ).unwrap();
        });
}
