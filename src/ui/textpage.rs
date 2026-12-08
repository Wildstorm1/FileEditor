/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use gpui_kit::{ Context, IntoElement, ParentElement, Render, Styled, Window, div, rgb };
use gpui_kit::component::theme;

pub struct TextPage {
    text: String
}

impl TextPage {
    pub fn new(
        text: String
    ) -> Self {
        Self {
            text: text
        }
    }
}

impl Render for TextPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .justify_center()
            .items_center()
            .shadow_lg()
            .text_xl()
            .child(format!("{}", &self.text))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(div().size_8().bg(theme::red_700()))
                    .child(div().size_8().bg(theme::green_700()))
                    .child(div().size_8().bg(theme::blue_700()))
                    .child(div().size_8().bg(theme::yellow_700()))
                    .child(div().size_8().bg(theme::orange_700()))
                    .child(div().size_8().bg(theme::purple_700())),
            )
    }
}