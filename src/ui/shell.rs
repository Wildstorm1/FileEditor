/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use gpui::{ AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div };
use super::textpage::TextPage;
use super::toolcards::ToolCards;
use super::navigation::{ AppRoute, Navigation };

pub struct MainShell {
    navigation: Entity<Navigation>,
    home: Entity<ToolCards>,
    explore: Entity<TextPage>,
    settings: Entity<TextPage>,
}

impl MainShell {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            navigation: cx.new(|cx| Navigation::new(cx)),
            home: cx.new(|cx| ToolCards::new(cx)),
            explore: cx.new(|_cx| TextPage::new("Explore".to_owned(), 0xF5F5FAFF)),
            settings: cx.new(|_cx| TextPage::new("Settings".to_owned(), 0xF5F5FAFF)),
        }
    }
}

impl Render for MainShell {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut inner_page = div()
            .size_full()
            .p_10();

        inner_page = match self.navigation.read(cx).active_route() {
            AppRoute::Home => inner_page.child(self.home.clone()),
            AppRoute::Explore => inner_page.child(self.explore.clone()),
            AppRoute::Settings => inner_page.child(self.settings.clone()),
        };

        div()
            .flex()
            .flex_row()
            .size_full()
            .child(self.navigation.clone())
            .child(inner_page)
    }
}