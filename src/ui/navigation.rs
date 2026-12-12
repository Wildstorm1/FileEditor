/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use gpui_kit::{ Context, EventEmitter, IntoElement, ParentElement, Render, Styled, Window, div, relative };
use gpui_kit::base::{ Side };
use gpui_kit::prelude::{ FluentBuilder };
use gpui_kit::component::{ Icon };
use gpui_kit::assets::{ IconName };
use gpui_kit::component::sidebar::{ Sidebar, SidebarGroup, SidebarMenu, SidebarMenuItem };
use gpui_kit::component::button::{ Button };
use super::pageevent::{ OpenPageEvent };

enum AppRoute {
    Home,
    Merge,
    Split,
}

impl AppRoute {
    fn id(&self) -> &'static str {
        match self {
            AppRoute::Home => "home",
            AppRoute::Merge => "merge",
            AppRoute::Split => "split",
        }
    }
}

pub struct Navigation {
    active_route: AppRoute,
    collapsed: bool,
}

impl Navigation {
    pub fn new() -> Self {
        Self {
            active_route: AppRoute::Home,
            collapsed: false,
        }
    }

    fn select_route(&mut self, route: AppRoute, cx: &mut Context<Self>) {
        self.active_route = route;

        cx.emit(
            match self.active_route {
                AppRoute::Home => OpenPageEvent::Home,
                AppRoute::Merge => OpenPageEvent::MergePDF,
                AppRoute::Split => OpenPageEvent::SplitPDF,
            }
        );
    }

    fn toggle_collapse(&mut self, cx: &mut Context<Self>) {
        self.collapsed = !self.collapsed;
        cx.notify();
    }
}

impl EventEmitter<OpenPageEvent> for Navigation {}

impl Render for Navigation {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .child(
                Sidebar::new("navigation-sidebar")
                    .border_1()
                    .side(Side::Right)
                    .collapsible(true)
                    .collapsed(self.collapsed)
                    .header(
                        div()
                            .flex()
                            .flex_row()
                            .w_full()
                            .justify_between()
                            .items_baseline()
                            .when(!self.collapsed, |this| {
                                this.child(
                                    div()
                                        .line_height(relative(1.0))
                                        .child("File Editor")
                                )
                            })
                            .child(
                                Button::new("navigation-collapse-toggle")
                                    .icon(
                                        Icon::new(
                                            if self.collapsed { IconName::Maximize } else { IconName::Minimize }
                                        )
                                    )
                                    .on_click(
                                        cx.listener(|this, _event, _window, cx| {
                                            this.toggle_collapse(cx);
                                        })
                                    )
                                    .tooltip(
                                        if self.collapsed { "Maximize" } else { "Minimize" }
                                    )
                            )
                    )
                    .child(
                        SidebarGroup::new("Navigation")
                            .child(
                                SidebarMenu::new()
                                    .child(
                                        SidebarMenuItem::new("Home")
                                            .icon(IconName::Building2)
                                            .on_click(cx.listener(|this, _event, _window, cx| {
                                                this.select_route(AppRoute::Home, cx);
                                            }))
                                    )
                                    .child(
                                        SidebarMenuItem::new("Merge")
                                            .icon(IconName::FilePlusCorner)
                                            .on_click(cx.listener(|this, _event, _window, cx| {
                                                this.select_route(AppRoute::Merge, cx);
                                            }))
                                    )
                                    .child(
                                        SidebarMenuItem::new("Split")
                                            .icon(IconName::Files)
                                            .on_click(cx.listener(|this, _event, _window, cx| {
                                                this.select_route(AppRoute::Split, cx);
                                            }))
                                    )
                            )
                    )
            )
    }
}