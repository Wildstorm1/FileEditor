/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

mod hello;
mod goodbye;

use gpui::{
    App, AppContext, Application, Context, IntoElement, ParentElement, Render, Styled, Window, WindowOptions, div, rgb
};
use gpui_material::{
    NavigationRail 
};
use crate::hello::HelloPage;
use crate::goodbye::GoodbyePage;

pub struct MainShell {}

impl MainShell {
    pub fn new() -> Self {
        Self {}
    }
}

impl Render for MainShell {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let hello_view = cx.new(|_cx| HelloPage::new("World".to_owned()));
        let goodbye_view = cx.new(|_cx| GoodbyePage::new("You".to_owned()));

        div()
            .flex()
            .flex_row()
            .size_full()
            .child(hello_view)
            .child(goodbye_view)
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        cx.open_window(
            WindowOptions {
                window_bounds: None,
                ..Default::default()
            },
            |_, cx| {
                cx.new(|_| MainShell::new())
            },
        )
        .unwrap();
    });
}
