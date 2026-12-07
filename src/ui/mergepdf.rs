/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use gpui::{ Context, IntoElement, ParentElement, Render, Styled, Window, div, rgb };

pub struct MergePDFRoot {}

impl MergePDFRoot {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {}
    }
}

impl Render for MergePDFRoot {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}