/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use super::file_card::FileCard;
use super::super::pdfs::{ InMemoryReader, InMemoryWriter, PDFDocument };
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{ ClickEvent, Context, ElementId, IntoElement, ParentElement, PathPromptOptions, Render, Styled, Window, div };
use gpui_kit::component::button::{ Button };
use gpui_kit::component::{ Icon };
use gpui_kit::assets::{ IconName };
use rfd::AsyncFileDialog;
use std::path::{ PathBuf };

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

/// Executes logic when add file is clicked
/// @param this - the state object the UI element belongs to
/// @param _event - the click event provided by the UI framework
/// @param _window - the state for the specific window
/// @param cx - the UI state context
fn on_add_file_click(
    this: &mut MergePDFRoot,
    _event: &ClickEvent,
    _window: &mut Window,
    cx: &mut Context<MergePDFRoot>
) {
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
            println!("Merge component file-add likely no longer exists {:?}", update_result);
        }
    })
    .detach();
}

/// Executes logic when add file is clicked
/// @param this - the state object the UI element belongs to
/// @param _event - the click event provided by the UI framework
/// @param _window - the state for the specific window
/// @param cx - the UI state context
fn on_merge_files_click(
    this: &mut MergePDFRoot,
    _event: &ClickEvent,
    _window: &mut Window,
    cx: &mut Context<MergePDFRoot>
) {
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
}

impl Render for MergePDFRoot {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut file_cards = vec![];

        for i in 0..self.file_paths.len() {
            let path = &self.file_paths[i];
            let file_name = path.file_name().unwrap().to_str().unwrap().to_owned();

            file_cards.push(
                FileCard::new(
                    ElementId::Name(format!("file-path-{}", i).into()),
                    file_name
                ).on_remove(cx.listener(move |this, _event, _window, cx| {
                    this.file_paths.remove(i);
                    cx.notify();
                }))
            );
        }

        div()
            .flex()
            .flex_col()
            .gap_8()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap_3()
                    .child(
                        Button::new("add-file")
                            .icon(Icon::new(IconName::Plus))
                            .tooltip("Add File")
                            .label("Add File")
                            .on_click(cx.listener(on_add_file_click))
                    )
                    .when(file_cards.len() > 0, |this| {
                        this.child(
                            Button::new("merge-save-file-button")
                                .icon(Icon::new(IconName::File))
                                .on_click(cx.listener(on_merge_files_click))
                                .tooltip("Merge and Save File")
                                .label("Merge")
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
                    .children(file_cards)
            )
    }
}