/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use super::file_card::FileCard;
use super::super::pdfs::{ InMemoryReader, InMemoryWriter, PDFDocument };
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{ ClickEvent, Context, ElementId, IntoElement, ParentElement, Render, Styled, Window, div };
use gpui_kit::component::button::{ Button };
use gpui_kit::component::{ Icon };
use gpui_kit::assets::{ IconName };
use rfd::{ AsyncFileDialog, FileHandle };
use std::io::{ BufReader, Cursor };
use std::fs::File;

pub struct MergePDFRoot {
    file_paths: Vec<FileHandle>,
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
    cx.spawn(async move |view_handle, cx| {
        let final_file_handles = AsyncFileDialog::new()
            .set_title("Select PDF")
            .add_filter("PDFs", &["pdf"])
            .pick_files()
            .await;

        if final_file_handles.is_none() {
            return;
        }

        let mut final_file_handles = final_file_handles.unwrap();

        let update_result = view_handle.update(cx, |_this, cx| {
            _this.file_paths.append(&mut final_file_handles);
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

        let mut documents = vec![];
        
        for path in input_file_paths {
            let document_reader;

            #[cfg(not(target_family = "wasm"))]
            {
                let path_buf = path.path().to_path_buf();
                let file = File::open(path_buf).unwrap();
                document_reader = InMemoryReader::new(BufReader::new(file)).unwrap()
            }

            #[cfg(target_family = "wasm")]
            {
                let bytes = path.read().await;
                document_reader = InMemoryReader::new(Cursor::new(bytes)).unwrap();
            }

            documents.push(PDFDocument::new_from_reader(document_reader).unwrap());
        };

        let merged_view = PDFDocument::merge(documents);

        #[cfg(not(target_family = "wasm"))]
        {
            let file = File::create(final_file_handle.path()).unwrap();
            let document_writer = InMemoryWriter::new(file);
            merged_view.write_to(document_writer).unwrap();
        }

        #[cfg(target_family = "wasm")]
        {
            let mut buffer = Vec::new();
            let document_writer = InMemoryWriter::new(&mut buffer);
            merged_view.write_to(document_writer).unwrap();
            final_file_handle.write(&buffer).await.unwrap();
        }
    })
    .detach();
}

impl Render for MergePDFRoot {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut file_cards = vec![];

        for i in 0..self.file_paths.len() {
            let file_handle = &self.file_paths[i];
            let file_name = file_handle.file_name();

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