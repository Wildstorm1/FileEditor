/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use gpui::{ AppContext, Context, ElementId, Entity, EventEmitter, IntoElement, ParentElement, Render, Styled, Subscription, Window, container_query, div, px };
use gpui_material::theme::{ CornerShape, TypeRole, LogicalEdges };
use gpui_material::{ Card, CardVariant, Text, Icon, IconName };
use super::pageevent::{ OpenPageEvent };

struct ToolCard {
    id: ElementId,
    on_click_event: OpenPageEvent,
    tool_name: String,
    tool_description: String,
}

impl ToolCard {
    pub fn new(
        id: ElementId,
        on_click_event: OpenPageEvent,
        tool_name: String,
        tool_description: String,
    ) -> Self {
        Self {
            id: id,
            on_click_event: on_click_event,
            tool_name: tool_name,
            tool_description: tool_description,
        }
    }
}

impl EventEmitter<OpenPageEvent> for ToolCard {}

impl Render for ToolCard {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.weak_entity();

        Card::new(self.id.clone())
            .variant(CardVariant::Outlined)
            .shape(CornerShape::uniform(8.0))
            .content_padding(LogicalEdges::all(10.0))
            .on_activate(move |_window, cx| {
                view.update(cx, |_this, cx| {
                    cx.emit(_this.on_click_event);
                }).unwrap();
            })
            .child(
                div()
                    .h_32()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .justify_start()
                    .items_start()
                    .child(
                        Icon::new(IconName::LightMode)
                            .filled(true)
                            .size(px(24.0))
                    )
                    .child(
                        Text::new(self.tool_name.clone())
                            .role(TypeRole::TitleLarge)
                            .wrap()
                    )
                    .child(
                        Text::new(self.tool_description.clone())
                            .role(TypeRole::BodySmall)
                            .wrap()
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
                ElementId::Name("merge-card".into()),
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
                ElementId::Name("split-card".into()),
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
                ElementId::Name("compress-card".into()),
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
                .children(tools)
        })
    }
}