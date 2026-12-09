/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use super::super::pdfs::{ InMemoryReader, InMemoryWriter, View };
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{ App, Context, ElementId, InteractiveElement, IntoElement, ParentElement, PathPromptOptions, Render, RenderOnce, StatefulInteractiveElement, Styled, Window, div, px };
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

/* --------------- CUSTOM CODE --------------- */

/*
fn save_to<P>(self, path: P, view: View) -> Result<(), ViewError>
    where P: AsRef<Path>
{
    let mut document = Document::with_version("1.5");

    // Inject a trailer, which just points to the catalog object at (0, 0)
    let mut trailer = Dictionary::new();
    trailer.set(b"Root", Object::Reference((0, 0)));
    document.trailer = trailer;

    // Create a catalog object, which contains document structure
    let mut catalog = Dictionary::new();
    catalog.set(b"Type", Object::Name(b"Catalog".to_vec()));
    catalog.set(b"Pages", Object::Reference((1, 0)));
    document.set_object((0, 0), catalog);

    // Create a root pages object, which is the root of the page tree
    let mut pages_root = Dictionary::new();
    pages_root.set(b"Type", Object::Name(b"Pages".to_vec()));
    pages_root.set(b"Count", Object::Integer(0));
    pages_root.set(b"Kids", Object::Array(vec![]));
    document.set_object((1, 0), pages_root);

    document.max_id = document.objects.len() as u32;

    match document.save(path) {
        Ok(_out) => {
            println!("document - {:?}", document);
            Ok(())
        },
        Err(err) => {
            println!("Error saving: {:?}", err);
            Err(ViewError {})
        }
    }
}
*/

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

                                let document_reader = InMemoryReader::new(
                                    input_file_paths[0].clone()
                                ).unwrap();

                                let lo_view = View::new(document_reader).unwrap();
                                println!("view - {:?}", lo_view);

                                let document_writer = InMemoryWriter::new(
                                    Into::<PathBuf>::into(final_file_handle)
                                ).unwrap();

                                lo_view.write_to(document_writer).unwrap();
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