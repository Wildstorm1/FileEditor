/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use gpui::{ AppContext, Context, EventEmitter, ElementId, Entity, IntoElement, ParentElement, Render, SharedString, Window, div };
use gpui_material::{ Icon, IconName, NavigationItem, NavigationItems, NavigationRail, NavigationRailState };
use super::pageevent::{ OpenPageEvent };

enum AppRoute {
    Home,
    Explore,
    Settings,
}

impl AppRoute {
    fn id(&self) -> &'static str {
        match self {
            AppRoute::Home => "home",
            AppRoute::Explore => "explore",
            AppRoute::Settings => "settings",
        }
    }
}

pub struct Navigation {
    active_route: AppRoute,
    rail_state: Entity<NavigationRailState>,
}

impl Navigation {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            active_route: AppRoute::Home,
            rail_state: cx.new(|_| NavigationRailState::default()),
        }
    }

    fn select_route(&mut self, id: &SharedString, cx: &mut Context<Self>) {
        self.active_route = match id.as_ref() {
            "explore" => AppRoute::Explore,
            "settings" => AppRoute::Settings,
            _ => AppRoute::Home,
        };

        cx.emit(
            match self.active_route {
                AppRoute::Home => OpenPageEvent::Home,
                AppRoute::Explore => OpenPageEvent::Explore,
                AppRoute::Settings => OpenPageEvent::Settings,
            }
        );
    }
}

impl EventEmitter<OpenPageEvent> for Navigation {}

impl Render for Navigation {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let destinations = NavigationItems::new(
            "main-nav",
            "label",
            [
                NavigationItem::new("home", "Home").icon(Icon::new(IconName::Add)),
                NavigationItem::new("explore", "Explore").icon(Icon::new(IconName::Archive)),
                NavigationItem::new("settings", "Settings").icon(Icon::new(IconName::Check)),
            ])
            .selected(self.active_route.id())
            .on_select(cx.listener(|this, id: &SharedString, _window, cx| {
                this.select_route(id, cx);
                cx.notify();
            }));

        let rail = NavigationRail::new(ElementId::Name("nav-rail".into()), destinations)
            .state(&self.rail_state);
        
        div()
            .child(rail)
    }
}