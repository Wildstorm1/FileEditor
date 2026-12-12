/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use gpui_kit::{ AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, Styled, Window, div };
use gpui_kit::component::{ ActiveTheme };

#[derive(IntoElement)]
pub struct FileCard {
    id: ElementId,
    children: Vec<AnyElement>,
}

impl ParentElement for FileCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        for element in elements {
            self.children.push(element);
        }
    }
}

impl FileCard {
    pub fn new(
        id: impl Into<ElementId>,
    ) -> Self {
        Self {
            id: id.into(),
            children: vec![],
        }
    }
}

impl RenderOnce for FileCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let children = self.children;

        div()
            .child(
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
                    .children(children)
            )
    }
}