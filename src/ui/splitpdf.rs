/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use super::super::pdfs::{ InMemoryReader, InMemoryWriter, PDFDocument };
use gpui_kit::prelude::{ FluentBuilder };
use gpui_kit::{ AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, PathPromptOptions, Render, StatefulInteractiveElement, Styled, Window, div, px };
use gpui_kit::component::button::Button;
use gpui_kit::component::slider::{ SliderState, Slider };
use gpui_kit::component::{ ActiveTheme, Icon, IconName };
use rfd::AsyncFileDialog;
use std::path::{ PathBuf };

pub struct SplitPDFRoot {
    file_path: Option<PathBuf>,
    slider_state: Entity<SliderState>,
}

impl SplitPDFRoot {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            file_path: None,
            slider_state: cx.new(|_| {
                SliderState::new()
                    .default_value(1.0..10.0)
                    .max(1.0)
                    .min(10.0)
                    .step(1.0)
            })
        }
    }
}

impl Render for SplitPDFRoot {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .w_full()
            .flex_wrap()
            .justify_start()
            .items_stretch()
            .content_start()
            .gap_3()
            .when(self.file_path.is_none(), |this| {
                this.child(
                    div()
                        .child(
                            div()
                                .id("add-file-card-split")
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
                                .on_click(cx.listener(|this, _event, window, cx| {
                                    let paths_receiver = cx.prompt_for_paths(PathPromptOptions {
                                        files: true,
                                        directories: false,
                                        multiple: false,
                                        prompt: Some("Select PDF".into()),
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
                                        let pdfs: Vec<_> = paths.into_iter()
                                            .filter(|p| {
                                                p.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("pdf"))
                                            })
                                            .filter(|p| {
                                                p.file_name().is_some()
                                            })
                                            .collect();

                                        if pdfs.len() != 1 {
                                            return;
                                        }

                                        let update_result = view_handle.update_in(cx, |this, window, cx| {
                                            this.file_path = Some(pdfs[0].clone());

                                            let document_reader = InMemoryReader::new(pdfs[0].clone()).unwrap();
                                            let document = PDFDocument::new_from_reader(document_reader).unwrap();
                                            let pages = document.num_pages();

                                            this.slider_state.update(cx, |state, cx| {
                                                state.set_max(pages as f32, window, cx);
                                                state.set_min(1.0, window, cx);
                                                state.set_step(1.0, window, cx);
                                                state.set_value(1.0..(pages as f32), window, cx);
                                            });

                                            cx.notify();
                                        });

                                        if update_result.is_err() {
                                            println!("Split component file-add likely no longer exists {:?}", update_result);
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
                                        .child("Add File")
                                        .child(
                                            Icon::new(IconName::Plus)
                                        )
                                )
                        )                    
                )
            })
            .when(self.file_path.is_some(), |this| {
                let file_name = self.file_path.as_ref().unwrap().file_name().unwrap().to_str().unwrap().to_owned();

                this.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(
                            div()
                                .child(
                                    div()
                                        .id("file-card-split")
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
                                                .min_w(px(200.0))
                                                .flex()
                                                .flex_col()
                                                .gap_3()
                                                .justify_start()
                                                .items_start()
                                                .child(file_name)
                                        )
                                )
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .gap_4()
                                .child(
                                    self.slider_state.read(cx)
                                        .value()
                                        .start()
                                        .to_string()
                                )
                                .child(
                                    Slider::new(&self.slider_state)
                                        .horizontal()
                                )
                                .child(
                                    self.slider_state.read(cx)
                                        .value()
                                        .end()
                                        .to_string()
                                )
                        )
                        .child(
                            Button::new("split-save-file-button")
                                .icon(
                                    Icon::new(IconName::File)
                                )
                                .on_click(cx.listener(|_this, _event, _window, cx| {
                                    cx.spawn(async move |view_handle, cx| {
                                        let final_file_handle = AsyncFileDialog::new()
                                            .set_title("Save File")
                                            .set_file_name("split_file.pdf")
                                            .add_filter("PDFs", &["pdf"])
                                            .save_file()
                                            .await;

                                        if final_file_handle.is_none() {
                                            return;
                                        }

                                        let low_range = view_handle.read_with(cx, |this, cx| {
                                            this.slider_state.read(cx).value().start() as usize
                                        }).unwrap();

                                        let high_range = view_handle.read_with(cx, |this, cx| {
                                            this.slider_state.read(cx).value().end() as usize
                                        }).unwrap();

                                        let file_path = view_handle.read_with(cx, |this, cx| {
                                            this.file_path.clone().unwrap()
                                        }).unwrap();

                                        let document_reader = InMemoryReader::new(file_path).unwrap();
                                        let document = PDFDocument::new_from_reader(document_reader).unwrap();
                                        let split_view = PDFDocument::split(document, low_range, high_range);

                                        let document_writer = InMemoryWriter::new(
                                            Into::<PathBuf>::into(final_file_handle.unwrap())
                                        ).unwrap();

                                        split_view.write_to(document_writer).unwrap();
                                    })
                                    .detach();
                                }))
                                .tooltip("Split and Save File")
                                .label("Split")
                        )
                )
            })
    }
}