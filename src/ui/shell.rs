/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use gpui_kit::{ AppContext, Context, Entity, IntoElement, InteractiveElement, ParentElement, Render, StatefulInteractiveElement, Styled, Subscription, Window, div };
use super::tool_cards::ToolCards;
use super::navigation::{ Navigation };
use super::page_event::{ OpenPageEvent };
use super::merge_pdf::{ MergePDFRoot };
use super::split_pdf::{ SplitPDFRoot };

enum AppPages {
    Home,
    MergePDF,
    SplitPDF,
}

pub struct MainShell {
    cur_page: AppPages,
    navigation: Entity<Navigation>,
    home: Entity<ToolCards>,
    merge_pdf: Entity<MergePDFRoot>,
    split_pdf: Entity<SplitPDFRoot>,
    subscriptions: Vec<Subscription>,
}

impl MainShell {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let navigation = cx.new(|cx| Navigation::new());
        let home = cx.new(|cx| ToolCards::new(cx));
        let merge_pdf = cx.new(|cx| MergePDFRoot::new(cx));
        let split_pdf = cx.new(|cx| SplitPDFRoot::new(cx));

        let navigation_sub = cx.subscribe(&navigation, |this: &mut Self, _emitter, event: &OpenPageEvent, cx| {
            this.cur_page = match *event {
                OpenPageEvent::Home => AppPages::Home,
                OpenPageEvent::MergePDF => AppPages::MergePDF,
                OpenPageEvent::SplitPDF => AppPages::SplitPDF,
            };
  
            cx.notify();
        });

        let home_sub = cx.subscribe(&home, |this: &mut Self, _emitter, event: &OpenPageEvent, cx| {
            this.cur_page = match *event {
                OpenPageEvent::Home => AppPages::Home,
                OpenPageEvent::MergePDF => AppPages::MergePDF,
                OpenPageEvent::SplitPDF => AppPages::SplitPDF,
            };
  
            cx.notify();
        });

        Self {
            cur_page: AppPages::Home,
            navigation: navigation,
            home: home,
            merge_pdf: merge_pdf,
            split_pdf: split_pdf,
            subscriptions: vec![
                navigation_sub,
                home_sub,
            ],
        }
    }
}

impl Render for MainShell {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut inner_page = div()
            .id("inner-page-container")
            .size_full()
            .overflow_y_scroll()
            .p_10();

        inner_page = match self.cur_page {
            AppPages::Home => inner_page.child(self.home.clone()),
            AppPages::MergePDF => inner_page.child(self.merge_pdf.clone()),
            AppPages::SplitPDF => inner_page.child(self.split_pdf.clone()),
        };

        div()
            .flex()
            .flex_row()
            .size_full()
            .child(self.navigation.clone())
            .child(inner_page)
    }
}