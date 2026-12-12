/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use super::file_card::FileCard;
use super::super::pdfs::{ InMemoryReader, InMemoryWriter, PDFDocument };
use gpui_kit::prelude::{ FluentBuilder };
use gpui_kit::{ AppContext, ClickEvent, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div };
use gpui_kit::component::button::Button;
use gpui_kit::component::slider::{ SliderState, Slider };
use gpui_kit::component::{ Icon };
use gpui_kit::assets::{ IconName };
use rfd::{ AsyncFileDialog, FileHandle };
use std::io::{ BufReader, Cursor };
use std::fs::File;

pub struct SplitPDFRoot {
    file_handle: Option<FileHandle>,
    slider_state: Entity<SliderState>,
}

impl SplitPDFRoot {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            file_handle: None,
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

/// Executes logic when add file is clicked
/// @param this - the state object the UI element belongs to
/// @param _event - the click event provided by the UI framework
/// @param _window - the state for the specific window
/// @param cx - the UI state context
fn on_add_file_click(
    this: &mut SplitPDFRoot,
    _event: &ClickEvent,
    _window: &mut Window,
    cx: &mut Context<SplitPDFRoot>
) {
    cx.spawn(async move |view_handle, cx| {
        let final_file_handle = AsyncFileDialog::new()
            .set_title("Select PDF")
            .add_filter("PDFs", &["pdf"])
            .pick_file()
            .await;

        if final_file_handle.is_none() {
            return;
        }

        let final_file_handle = final_file_handle.unwrap();
        let document_reader;

        #[cfg(not(target_family = "wasm"))]
        {
            let path = final_file_handle.path().to_path_buf();
            let file = File::open(path).unwrap();
            document_reader = InMemoryReader::new(BufReader::new(file)).unwrap()
        }

        #[cfg(target_family = "wasm")]
        {
            let bytes = final_file_handle.read().await;
            document_reader = InMemoryReader::new(Cursor::new(bytes)).unwrap();
        }

        let document = PDFDocument::new_from_reader(document_reader).unwrap();
        let pages = document.num_pages();

        let update_result = view_handle.update_in(cx, |this, window, cx| {
            this.file_handle = Some(final_file_handle);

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
}

/// Executes logic when add file is clicked
/// @param this - the state object the UI element belongs to
/// @param _event - the click event provided by the UI framework
/// @param _window - the state for the specific window
/// @param cx - the UI state context
fn on_split_file_click(
    this: &mut SplitPDFRoot,
    _event: &ClickEvent,
    _window: &mut Window,
    cx: &mut Context<SplitPDFRoot>
) {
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

        let final_file_handle = final_file_handle.unwrap();

        let low_range = view_handle.read_with(cx, |this, cx| {
            this.slider_state.read(cx).value().start() as usize
        }).unwrap();

        let high_range = view_handle.read_with(cx, |this, cx| {
            this.slider_state.read(cx).value().end() as usize
        }).unwrap();

        let file_handle = view_handle.read_with(cx, |this, cx| {
            this.file_handle.clone().unwrap()
        }).unwrap();

        let document_reader;

        #[cfg(not(target_family = "wasm"))]
        {
            let path = file_handle.path().to_path_buf();
            let file = File::open(path).unwrap();
            document_reader = InMemoryReader::new(BufReader::new(file)).unwrap()
        }

        #[cfg(target_family = "wasm")]
        {
            let bytes = file_handle.read().await;
            document_reader = InMemoryReader::new(Cursor::new(bytes)).unwrap();
        }

        let document = PDFDocument::new_from_reader(document_reader).unwrap();
        let split_view = PDFDocument::split(document, low_range, high_range);

        #[cfg(not(target_family = "wasm"))]
        {
            let file = File::create(final_file_handle.path()).unwrap();
            let document_writer = InMemoryWriter::new(file);
            split_view.write_to(document_writer).unwrap();
        }

        #[cfg(target_family = "wasm")]
        {
            let mut buffer = Vec::new();
            let document_writer = InMemoryWriter::new(&mut buffer);
            split_view.write_to(document_writer).unwrap();
            final_file_handle.write(&buffer).await.unwrap();
        }
    })
    .detach();
}

impl Render for SplitPDFRoot {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_8()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap_3()
                    .when(self.file_handle.is_none(), |this| {
                        this.child(
                            Button::new("add-file")
                                .icon(Icon::new(IconName::Plus))
                                .tooltip("Add File")
                                .label("Add File")
                                .on_click(cx.listener(on_add_file_click))
                        )
                    })
                    .when(self.file_handle.is_some(), |this| {
                        this.child(
                            Button::new("split-save-file-button")
                                .icon(Icon::new(IconName::File))
                                .on_click(cx.listener(on_split_file_click))
                                .tooltip("Split and Save File")
                                .label("Split")
                        )
                    })
            )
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
                    .when(self.file_handle.is_some(), |this| {
                        let file_name = self.file_handle.as_ref().unwrap().file_name();

                        this.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_3()
                                .child(
                                    FileCard::new(
                                        format!("{}-{}", "selected-file-card", file_name),
                                        file_name
                                    )
                                    .on_remove(cx.listener(move |this, _event, _window, cx| {
                                        this.file_handle = None;
                                        cx.notify();
                                    }))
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
                        )
                    })
            )
    }
}