/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use super::super::pdfs::{ InMemoryReader, InMemoryWriter, PDFDocument };
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{ App, ClickEvent, Context, ElementId, InteractiveElement, IntoElement, ParentElement, PathPromptOptions, Render, RenderOnce, StatefulInteractiveElement, Styled, WeakEntity, Window, div, px };
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ ActiveTheme, Icon };
use gpui_kit::assets::{ IconName };
use rfd::AsyncFileDialog;
use std::path::{ PathBuf };

#[derive(IntoElement)]
struct PDFFileCard {
    id: ElementId,
    file_path: PathBuf,
    on_remove_callback: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
}

impl PDFFileCard {
    pub fn new(
        id: ElementId,
        file_path: PathBuf,
    ) -> Self {
        Self {
            id: id,
            file_path: file_path,
            on_remove_callback: None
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

impl RenderOnce for PDFFileCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let file_name = self.file_path.file_name().unwrap().to_str().unwrap().to_owned();
        let on_remove_callback = self.on_remove_callback;

        div()
            .child(
                div()
                    .id(self.id)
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
                                    .child(
                                        Button::new("remove_file_from_list")
                                            .danger()
                                            .icon(Icon::new(IconName::Close))
                                            .on_click(move |event, window, cx| {
                                                if on_remove_callback.is_some() {
                                                    on_remove_callback.as_ref().unwrap()(event, window, cx);
                                                }
                                            })
                                    )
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
            file_cards.push(
                PDFFileCard::new(
                    ElementId::Name(format!("file-path-{}", i).into()),
                    path.clone()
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