/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

mod hello;
mod goodbye;
mod navigation;

use gpui::{
    AppContext, Context, Entity, IntoElement, ParentElement, QuitMode, Render, Styled, Window, WindowOptions, div, rgb
};
use gpui_material::{ MaterialRoot, MaterialTheme };
use crate::hello::HelloPage;
use crate::goodbye::GoodbyePage;
use crate::navigation::Navigation;

pub struct MainShell {
    navigation: Entity<Navigation>,
    hello_view: Entity<HelloPage>,
    goodbye_view: Entity<GoodbyePage>,
}

impl MainShell {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            navigation: cx.new(|cx| Navigation::new(cx)),
            hello_view: cx.new(|_cx| HelloPage::new("World".to_owned())),
            goodbye_view: cx.new(|_cx| GoodbyePage::new("You".to_owned())),
        }
    }
}

impl Render for MainShell {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .size_full()
            .child(self.navigation.clone())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .size_full()
                    .child(self.hello_view.clone())
                    .child(self.goodbye_view.clone())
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
                |_, cx| cx.new(|cx| MainShell::new(cx))
            ).unwrap();
        });
}
