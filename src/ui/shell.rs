/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use gpui::{ AppContext, Context, Entity, IntoElement, InteractiveElement, ParentElement, Render, StatefulInteractiveElement, Styled, Subscription, Window, div };
use super::textpage::TextPage;
use super::toolcards::ToolCards;
use super::navigation::{ Navigation };
use super::pageevent::{ OpenPageEvent };
use super::mergepdf::{ MergePDFRoot };
use super::splitpdf::{ SplitPDFRoot };
use super::compresspdf::{ CompressPDFRoot };

enum AppPages {
    Home,
    Explore,
    Settings,
    MergePDF,
    SplitPDF,
    CompressPDF,
}

pub struct MainShell {
    cur_page: AppPages,
    navigation: Entity<Navigation>,
    home: Entity<ToolCards>,
    explore: Entity<TextPage>,
    settings: Entity<TextPage>,
    merge_pdf: Entity<MergePDFRoot>,
    split_pdf: Entity<SplitPDFRoot>,
    compress_pdf: Entity<CompressPDFRoot>,
    subscriptions: Vec<Subscription>,
}

impl MainShell {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let navigation = cx.new(|cx| Navigation::new(cx));
        let home = cx.new(|cx| ToolCards::new(cx));
        let explore = cx.new(|_cx| TextPage::new("Explore".to_owned(), 0xF5F5FAFF));
        let settings = cx.new(|_cx| TextPage::new("Settings".to_owned(), 0xF5F5FAFF));
        let merge_pdf = cx.new(|cx| MergePDFRoot::new(cx));
        let split_pdf = cx.new(|cx| SplitPDFRoot::new(cx));
        let compress_pdf = cx.new(|cx| CompressPDFRoot::new(cx));

        let navigation_sub = cx.subscribe(&navigation, |this: &mut Self, _emitter, event: &OpenPageEvent, cx| {
            this.cur_page = match *event {
                OpenPageEvent::Home => AppPages::Home,
                OpenPageEvent::Explore => AppPages::Explore,
                OpenPageEvent::Settings => AppPages::Settings,
                OpenPageEvent::MergePDF => AppPages::MergePDF,
                OpenPageEvent::SplitPDF => AppPages::SplitPDF,
                OpenPageEvent::CompressPDF => AppPages::CompressPDF,
            };
  
            cx.notify();
        });

        let home_sub = cx.subscribe(&home, |this: &mut Self, _emitter, event: &OpenPageEvent, cx| {
            this.cur_page = match *event {
                OpenPageEvent::Home => AppPages::Home,
                OpenPageEvent::Explore => AppPages::Explore,
                OpenPageEvent::Settings => AppPages::Settings,
                OpenPageEvent::MergePDF => AppPages::MergePDF,
                OpenPageEvent::SplitPDF => AppPages::SplitPDF,
                OpenPageEvent::CompressPDF => AppPages::CompressPDF,
            };
  
            cx.notify();
        });

        Self {
            cur_page: AppPages::Home,
            navigation: navigation,
            home: home,
            explore: explore,
            settings: settings,
            merge_pdf: merge_pdf,
            split_pdf: split_pdf,
            compress_pdf: compress_pdf,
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
            AppPages::Explore => inner_page.child(self.explore.clone()),
            AppPages::Settings => inner_page.child(self.settings.clone()),
            AppPages::MergePDF => inner_page.child(self.merge_pdf.clone()),
            AppPages::SplitPDF => inner_page.child(self.split_pdf.clone()),
            AppPages::CompressPDF => inner_page.child(self.compress_pdf.clone()),
        };

        div()
            .flex()
            .flex_row()
            .size_full()
            .child(self.navigation.clone())
            .child(inner_page)
    }
}