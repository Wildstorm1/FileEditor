/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use gpui::{ AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div };
use super::textpage::TextPage;
use super::navigation::{ AppRoute, Navigation };

pub struct MainShell {
    navigation: Entity<Navigation>,
    home: Entity<TextPage>,
    explore: Entity<TextPage>,
    settings: Entity<TextPage>,
}

impl MainShell {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            navigation: cx.new(|cx| Navigation::new(cx)),
            home: cx.new(|_cx| TextPage::new("Home".to_owned(), 0xF5F5FAFF)),
            explore: cx.new(|_cx| TextPage::new("Explore".to_owned(), 0xF5F5FAFF)),
            settings: cx.new(|_cx| TextPage::new("Settings".to_owned(), 0xF5F5FAFF)),
        }
    }
}

impl Render for MainShell {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let component = div()
            .flex()
            .flex_row()
            .size_full()
            .child(self.navigation.clone());

        match self.navigation.read(cx).active_route() {
            AppRoute::Home => component.child(self.home.clone()),
            AppRoute::Explore => component.child(self.explore.clone()),
            AppRoute::Settings => component.child(self.settings.clone()),
        }
    }
}