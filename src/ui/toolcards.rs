/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use gpui_kit::{ AppContext, Context, ElementId, Entity, EventEmitter, InteractiveElement, IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled, Subscription, Window, container_query, div, px };
use gpui_kit::component::{ ActiveTheme, Icon, IconName };
use super::pageevent::{ OpenPageEvent };

struct ToolCard {
    id: ElementId,
    on_click_event: OpenPageEvent,
    tool_name: String,
    tool_description: String,
}

impl ToolCard {
    pub fn new(
        id: impl Into<ElementId>,
        on_click_event: OpenPageEvent,
        tool_name: String,
        tool_description: String,
    ) -> Self {
        Self {
            id: id.into(),
            on_click_event: on_click_event,
            tool_name: tool_name,
            tool_description: tool_description,
        }
    }
}

impl EventEmitter<OpenPageEvent> for ToolCard {}

impl Render for ToolCard {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id(self.id.clone())
            .flex()
            .flex_col()
            .size_full()
            .min_h_32()
            .p_4()
            .gap_3()
            .justify_start()
            .items_start()
            .rounded(cx.theme().radius)
            .border_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().background)
            .cursor_pointer()
            .hover(|style| style.bg(cx.theme().secondary))
            .on_click(cx.listener(|this, _event, _window, cx| {
                cx.emit(this.on_click_event);
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .p_2()
                    .min_h_32()
                    .h_full()
                    .gap_3()
                    .justify_start()
                    .items_start()
                    .child(
                        Icon::new(IconName::Sun)
                    )
                    .child(
                        div()
                            .child(self.tool_name.clone())
                    )
                    .child(
                        div()
                            .child(self.tool_description.clone())
                    )
            )
    }
}

pub struct ToolCards {
    children: Vec<Entity<ToolCard>>,
    subscriptions: Vec<Subscription>,
}

impl ToolCards {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let merge_card = cx.new(|_cx| {
            ToolCard::new(
                "merge-pdf",
                OpenPageEvent::MergePDF,
                "Merge PDF".to_owned(),
                "Easily combine multiple PDFs together in any order.".to_owned()
            )
        });

        let merge_card_sub = cx.subscribe(&merge_card, |_this, _card, event: &OpenPageEvent, cx| {
            cx.emit(*event);
        });

        let split_card = cx.new(|_cx| {
            ToolCard::new(
                "split-pdf",
                OpenPageEvent::SplitPDF,
                "Split PDF".to_owned(),
                "Separate out one or more pages into new PDFs.".to_owned()
            )
        });

        let split_card_sub = cx.subscribe(&split_card, |_this, _card, event: &OpenPageEvent, cx| {
            cx.emit(*event);
        });

        let compress_card = cx.new(|_cx| {
            ToolCard::new(
                "compress-pdf",
                OpenPageEvent::CompressPDF,
                "Compress PDF".to_owned(),
                "Optimize your PDF for size while retaining quality.".to_owned()
            )
        });

        let compress_card_sub = cx.subscribe(&compress_card, |_this, _card, event: &OpenPageEvent, cx| {
            cx.emit(*event);
        });

        Self {
            children: vec![
                merge_card,
                split_card,
                compress_card,
            ],
            subscriptions: vec![
                merge_card_sub,
                split_card_sub,
                compress_card_sub,
            ],
        }
    }
}

impl EventEmitter<OpenPageEvent> for ToolCards {}

impl Render for ToolCards {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let min_col_width = px(200.0);
        let gap = px(12.0);
        let tools = self.children.clone();

        container_query(move |bounds, _window, _cx| {
            let available_width = bounds.width;
            let cols = ((available_width + gap) / (min_col_width + gap))
                .floor()
                .max(1.0) as u16;

            div()
                .grid()
                .grid_cols(cols)
                .gap(gap)
                .w_full()
                .items_stretch()
                .children(tools)
        })
    }
}