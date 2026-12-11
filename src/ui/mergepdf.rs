/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use super::super::pdfs::{ InMemoryReader, InMemoryWriter, PDFDocument };
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{ App, Context, ElementId, InteractiveElement, IntoElement, ParentElement, PathPromptOptions, Render, RenderOnce, StatefulInteractiveElement, Styled, WeakEntity, Window, div, px };
use gpui_kit::component::button::Button;
use gpui_kit::component::{ ActiveTheme, Icon, IconName };
use gpui_kit::component::group_box::{ GroupBox, GroupBoxVariants };
use rfd::AsyncFileDialog;
use std::path::{ PathBuf };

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
                GroupBox::new()
                    .outline()
                    .child(
                        div()
                            .h_32()
                            .w(px(200.0))
                            .flex()
                            .flex_col()
                            .gap_3()
                            .justify_start()
                            .items_start()
                            .child(
                                Icon::new(IconName::Sun)
                            )
                            .child(file_name)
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
        let mut file_cards = vec![];

        for i in 0..self.file_paths.len() {
            let path = &self.file_paths[i];
            file_cards.push(PDFFileCard::new(ElementId::Name(format!("file-path-{}", i).into()), path.clone()));
        }

        div()
            .flex()
            .flex_col()
            .gap_8()
            .when(file_cards.len() > 0, |this| {
                this.child(
                    Button::new("merge-save-file-button")
                        .icon(
                            Icon::new(IconName::File)
                        )
                        .on_click(cx.listener(|this, _event, _window, cx| {
                            cx.spawn(async move |view_handle, cx| {
                                let final_file_handle = AsyncFileDialog::new()
                                    .set_title("Save File")
                                    .set_file_name("merged_files.pdf")
                                    .add_filter("PDFs", &["pdf"])
                                    .save_file()
                                    .await;

                                if final_file_handle.is_none() {
                                    return;
                                }

                                let final_file_handle = final_file_handle.unwrap();

                                let input_file_paths = view_handle.read_with(cx, |this, cx| {
                                    this.file_paths.clone()
                                }).unwrap();

                                let documents = input_file_paths.iter().map(|path| {
                                    let document_reader = InMemoryReader::new(path.clone()).unwrap();

                                    PDFDocument::new_from_reader(document_reader).unwrap()
                                }).collect::<Vec<_>>();

                                let merged_view = PDFDocument::merge(documents);

                                let document_writer = InMemoryWriter::new(
                                    Into::<PathBuf>::into(final_file_handle)
                                ).unwrap();

                                merged_view.write_to(document_writer).unwrap();
                            })
                            .detach();
                        }))
                        .tooltip("Merge and Save File")
                        .label("Merge")
                )
            })
            .child(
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
                                div()
                                    .id("add-file-card")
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
                                        let paths_receiver = cx.prompt_for_paths(PathPromptOptions {
                                            files: true,
                                            directories: false,
                                            multiple: true,
                                            prompt: Some("Select PDFs".into()),
                                        });

                                        cx.spawn(async move |view_handle, cx| {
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
                                    }))
                                    .child(
                                        div()
                                            .h_32()
                                            .min_w(px(200.0))
                                            .flex()
                                            .flex_col()
                                            .gap_3()
                                            .justify_start()
                                            .items_start()
                                            .child("Add Files")
                                            .child(
                                                Icon::new(IconName::Plus)
                                            )
                                    )
                            )
                    )
            )
    }
}