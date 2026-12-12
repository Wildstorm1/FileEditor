/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{ Button, ButtonVariants };
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{ AnyElement, App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, Styled, Window, div, px };
use gpui_kit::component::{ ActiveTheme, Icon };

#[derive(IntoElement)]
pub struct FileCard {
    id: ElementId,
    children: Vec<AnyElement>,
    file_name: String,
    on_remove_callback: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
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
        file_name: String,
    ) -> Self {
        Self {
            id: id.into(),
            children: vec![],
            file_name: file_name,
            on_remove_callback: None,
        }
    }

    pub fn on_remove(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_remove_callback = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for FileCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let file_name = self.file_name;
        let on_remove_callback = self.on_remove_callback;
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
                    .child(
                        div()
                            .h_32()
                            .w(px(200.0))
                            .flex()
                            .flex_col()
                            .gap_3()
                            .items_start()
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .w_full()
                                    .justify_between()
                                    .child(
                                        Icon::new(IconName::File)
                                            .size_10()
                                    )
                                    .when(on_remove_callback.is_some(), |this| {
                                        this.child(
                                            Button::new("remove_file_button")
                                                .danger()
                                                .icon(Icon::new(IconName::Close))
                                                .on_click(move |event, window, cx| {
                                                    on_remove_callback.as_ref().unwrap()(event, window, cx);
                                                })
                                        )
                                    })
                            )
                            .child(file_name)
                            .children(children)
                    )
            )
    }
}