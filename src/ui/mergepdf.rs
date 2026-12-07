/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use gpui::{ App, Context, ElementId, IntoElement, ParentElement, PathPromptOptions, Render, RenderOnce, Styled, Window, div, px };
use gpui_material::theme::{ CornerShape, TypeRole };
use gpui_material::{ Card, CardVariant, Icon, IconName, LogicalEdges, Text };
use std::path::PathBuf;

#[derive(IntoElement)]
struct PDFFileCard {
    id: ElementId,
    file_path: PathBuf
}

impl PDFFileCard {
    pub fn new(
        id: ElementId,
        file_path: PathBuf
    ) -> Self {
        Self {
            id: id,
            file_path: file_path,
        }
    }
}

impl RenderOnce for PDFFileCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let file_name = self.file_path.file_name().unwrap().to_str().unwrap().to_owned();

        div()
            .child(
                Card::new(self.id.clone())
                    .variant(CardVariant::Outlined)
                    .shape(CornerShape::uniform(8.0))
                    .content_padding(LogicalEdges::all(10.0))
                    .on_activate(move |_window, cx| {
                        println!("Clicked file: {:?}", file_name);
                    })
                    .child(
                        div()
                            .h_32()
                            .min_w(px(200.0))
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
                                Text::new(self.file_path.file_name().unwrap().to_str().unwrap())
                                    .role(TypeRole::TitleLarge)
                                    .wrap()
                            )
                    )                
            )
    }
}

pub struct MergePDFRoot {
    file_paths: Vec<PathBuf>,
}

impl MergePDFRoot {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            file_paths: vec![],
        }
    }
}

impl Render for MergePDFRoot {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.weak_entity();
        let mut file_cards = vec![];

        for i in 0..self.file_paths.len() {
            let path = &self.file_paths[i];
            file_cards.push(PDFFileCard::new(ElementId::Name(format!("file-path-{}", i).into()), path.clone()));
        }

        div()
            .flex()
            .flex_row()
            .w_full()
            .flex_wrap()
            .justify_start()
            .items_stretch()
            .content_start()
            .gap_3()
            .children(file_cards)
            .child(
                div()
                    .child(
                        Card::new("add-file")
                            .variant(CardVariant::Outlined)
                            .shape(CornerShape::uniform(8.0))
                            .content_padding(LogicalEdges::all(10.0))
                            .on_activate(move |_window, cx| {
                                let view_handle = view.clone();

                                let paths_receiver = cx.prompt_for_paths(PathPromptOptions {
                                    files: true,
                                    directories: false,
                                    multiple: true,
                                    prompt: Some("Select PDFs".into()),
                                });

                                cx.spawn(async move |cx| {
                                    let paths = paths_receiver.await;

                                    if paths.is_err() {
                                        return;
                                    }

                                    let paths = paths.unwrap();

                                    if paths.is_err() {
                                        return;
                                    }

                                    let paths = paths.unwrap();

                                    if paths.is_none() {
                                        return;
                                    }

                                    let paths = paths.unwrap();
                                    let mut pdfs: Vec<_> = paths.into_iter()
                                        .filter(|p| {
                                            p.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("pdf"))
                                        })
                                        .filter(|p| {
                                            p.file_name().is_some()
                                        })
                                        .collect();

                                    let update_result = view_handle.update(cx, |_this, cx| {
                                        _this.file_paths.append(&mut pdfs);
                                        cx.notify();
                                    });

                                    if update_result.is_err() {
                                        println!("Component file-add likely no longer exists {:?}", update_result);
                                    }
                                })
                                .detach();
                            })
                            .child(
                                div()
                                    .h_32()
                                    .min_w(px(200.0))
                                    .flex()
                                    .flex_col()
                                    .gap_3()
                                    .justify_start()
                                    .items_start()
                                    .child(
                                        Text::new("Add Files")
                                            .role(TypeRole::TitleLarge)
                                            .wrap()
                                    )
                                    .child(
                                        Icon::new(IconName::Add)
                                            .filled(true)
                                            .size(px(24.0))
                                    )
                            )                        
                    )
            )
    }
}