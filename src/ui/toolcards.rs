/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use gpui::{ AppContext, Context, ElementId, Entity, IntoElement, ParentElement, Render, Styled, Window, container_query, div, px };
use gpui_material::theme::{ CornerShape, TypeRole, LogicalEdges };
use gpui_material::{ Card, CardVariant, Text, Icon, IconName };

struct ToolCard {
    id: ElementId,
    tool_name: String,
    tool_description: String,
}

impl ToolCard {
    pub fn new(
        id: ElementId,
        tool_name: String,
        tool_description: String,
    ) -> Self {
        Self {
            id: id,
            tool_name: tool_name,
            tool_description: tool_description,
        }
    }
}

impl Render for ToolCard {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        Card::new(self.id.clone())
            .variant(CardVariant::Outlined)
            .shape(CornerShape::uniform(8.0))
            .content_padding(LogicalEdges::all(10.0))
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
}

impl ToolCards {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut children= vec![];

        children.push(cx.new(|_cx| {
            ToolCard::new(
                ElementId::Name("merge-card".into()),
                "Merge PDF".to_owned(),
                "Easily combine multiple PDFs together in any order.".to_owned()
            )
        }));

        children.push(cx.new(|_cx| {
            ToolCard::new(
                ElementId::Name("split-card".into()),
                "Split PDF".to_owned(),
                "Separate out one or more pages into new PDFs.".to_owned()
            )
        }));

        children.push(cx.new(|_cx| {
            ToolCard::new(
                ElementId::Name("compress-card".into()),
                "Compress PDF".to_owned(),
                "Optimize your PDF for size while retaining quality.".to_owned()
            )
        }));

        Self {
            children: children,
        }
    }
}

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