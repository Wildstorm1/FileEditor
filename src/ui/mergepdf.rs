/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{ App, Context, ElementId, InteractiveElement, IntoElement, ParentElement, PathPromptOptions, Render, RenderOnce, StatefulInteractiveElement, Styled, Window, div, px };
use gpui_kit::component::button::Button;
use gpui_kit::component::{ ActiveTheme, Icon, IconName };
use gpui_kit::component::group_box::{ GroupBox, GroupBoxVariants };
use std::collections::{ BTreeMap, HashSet };
use lopdf::content::{ Content, Operation };
use lopdf::{ Document, Dictionary, Error, Object, ObjectId, Stream, Bookmark };
use rfd::AsyncFileDialog;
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

/*
 * @param doc - the document to search through\
 * @param page_id - the dictionary key of a page in the document\
 * @param key - the attribute whose value we want to obtain\
 * @return the value of the given attribute in the given page, following\
 * references in the object graph until a value is found\
 * @assumes - assumes the attribute name is inheritable via the PDF spec
 */
fn search_for_inheritable_page_attribute(
    doc: &Document,
    page_id: ObjectId,
    attribute_name: &[u8]
) -> lopdf::Result<Option<Object>> {
    let mut current_page_id = page_id;
    let mut visited = HashSet::new();

    loop {
        // Detect if we have already visited a dictionary key, which indicates a cycle
        // in the page tree
        if !visited.insert(current_page_id) {
            return Err(Error::ReferenceCycle(current_page_id));
        }

        // Get the attribute with name 'key' from the page dictionary
        let page_data = doc.get_dictionary(current_page_id)?;
        let page_attribute = page_data.get(attribute_name);

        if page_attribute.is_ok() {
            let object = page_attribute.unwrap();

            // Resolve reference chain into a non-reference for the purpose of detecting inheritance
            match doc.dereference(object) {
                Ok((_, Object::Null)) => {}, // Reference ended in a null, try inheriting from parent
                Ok(_) => return Ok(Some(object.clone())), // Return the object or reference
                Err(Error::ObjectNotFound(_)) => {}, // Object not found, try inheriting from parent
                Err(error) => return Err(error), // Irrecoverable Error - forward outwards
            }
        }

        // If no attribute exists on the given page, attempt to inherit that value from parent
        match page_data.get(b"Parent") {
            Err(_) => return Ok(None), // No parent, no further search is possible
            Ok(Object::Null) => return Ok(None), // Null parent, no further search is possible
            Ok(parent) => {
                current_page_id = parent.as_reference()? // Parent to search - value is reference for valid PDFs
            },
        }
    }
}

/*
 * @param doc - the document to search through\
 * @param page_id - the dictionary key of a page in the document\
 * @return a copy of the given page but with inheritable values\
 * referenced directly in the pages dictionary
 */
fn inherit_page_attributes(
    doc: &Document,
    page_id: ObjectId
) -> lopdf::Result<Dictionary> {
    let mut page = doc.get_dictionary(page_id)?.clone();

    let media_box = search_for_inheritable_page_attribute(doc, page_id, b"MediaBox")?
        .ok_or_else(|| Error::DictKey("MediaBox".to_string()))?;

    let crop_box = search_for_inheritable_page_attribute(doc, page_id, b"CropBox")?
        .unwrap_or_else(|| media_box.clone());

    let resources = search_for_inheritable_page_attribute(doc, page_id, b"Resources")?
        .unwrap_or_else(|| Object::Dictionary(Dictionary::new()));

    let rotation = search_for_inheritable_page_attribute(doc, page_id, b"Rotate")?
        .unwrap_or(Object::Integer(0));

    page.set("MediaBox", media_box);
    page.set("CropBox", crop_box);
    page.set("Resources", resources);
    page.set("Rotate", rotation);

    Ok(page)
}

fn merge(docs: Vec<PathBuf>, save_path: PathBuf) -> Option<Document> {
    let mut documents = vec![];

    docs.iter().for_each(|path| {
        documents.push(Document::load(path.clone()).unwrap());
    });

    // Define a starting `max_id` (will be used as start index for object_ids).
    let mut max_id = 1;
    let mut pagenum = 1;
    // Collect all Documents Objects grouped by a map
    let mut documents_pages = BTreeMap::new();
    let mut documents_objects = BTreeMap::new();
    let mut document = Document::with_version("1.5");

    for mut doc in documents {
        let mut first = false;
        // Resolve inheritance before renumbering can make a missing reference alias another object.
        for page_id in doc.get_pages().into_values() {
            let page = inherit_page_attributes(&doc, page_id).unwrap();
            doc.objects.insert(page_id, Object::Dictionary(page));
        }
        doc.renumber_objects_with(max_id);

        max_id = doc.max_id + 1;

        documents_pages.extend(
            doc
                    .get_pages()
                    .into_iter()
                    .map(|(_, object_id)| {
                        // Adds an entry in the outline section for each document
                        if !first {
                            let bookmark = Bookmark::new(String::from(format!("Page_{}", pagenum)), [0.0, 0.0, 1.0], 0, object_id);
                            document.add_bookmark(bookmark, None);
                            first = true;
                            pagenum += 1;
                        }

                        (
                            object_id,
                            doc.get_object(object_id).unwrap().to_owned(),
                        )
                    })
                    .collect::<BTreeMap<ObjectId, Object>>(),
        );
        documents_objects.extend(doc.objects);
    }

    // "Catalog" and "Pages" are mandatory.
    let mut catalog_object: Option<(ObjectId, Object)> = None;
    let mut pages_object: Option<(ObjectId, Object)> = None;

    // Process all objects except "Page" type
    for (object_id, object) in documents_objects.iter() {
        // We have to ignore "Page" (as are processed later), "Outlines" and "Outline" objects.
        // All other objects should be collected and inserted into the main Document.
        match object.type_name().unwrap_or(b"") {
            b"Catalog" => {
                // Collect a first "Catalog" object and use it for the future "Pages".
                catalog_object = Some((
                    if let Some((id, _)) = catalog_object {
                        id
                    } else {
                        *object_id
                    },
                    object.clone(),
                ));
            }
            b"Pages" => {
                // Collect and update a first "Pages" object and use it for the future "Catalog"
                // We have also to merge all dictionaries of the old and the new "Pages" object
                if let Ok(dictionary) = object.as_dict() {
                    let mut dictionary = dictionary.clone();
                    if let Some((_, ref object)) = pages_object {
                        if let Ok(old_dictionary) = object.as_dict() {
                            dictionary.extend(old_dictionary);
                        }
                    }

                    pages_object = Some((
                        if let Some((id, _)) = pages_object {
                            id
                        } else {
                            *object_id
                        },
                        Object::Dictionary(dictionary),
                    ));
                }
            }
            b"Page" => {}     // Ignored, processed later and separately
            b"Outlines" => {} // Ignored, not supported yet
            b"Outline" => {}  // Ignored, not supported yet
            _ => {
                document.objects.insert(*object_id, object.clone());
            }
        }
    }

    // If no "Pages" object found, abort.
    if pages_object.is_none() {
        println!("Pages root not found.");

        return None;
    }

    // Iterate over all "Page" objects and collect into the parent "Pages" created before
    for (object_id, object) in documents_pages.iter() {
        if let Ok(dictionary) = object.as_dict() {
            let mut dictionary = dictionary.clone();
            dictionary.set("Parent", pages_object.as_ref().unwrap().0);

            document
                    .objects
                    .insert(*object_id, Object::Dictionary(dictionary));
        }
    }

    // If no "Catalog" found, abort.
    if catalog_object.is_none() {
        println!("Catalog root not found.");

        return None;
    }

    let catalog_object = catalog_object.unwrap();
    let pages_object = pages_object.unwrap();

    // Build a new "Pages" with updated fields
    if let Ok(dictionary) = pages_object.1.as_dict() {
        let mut dictionary = dictionary.clone();

        // The rebuilt root has no parent, even when an original node did.
        dictionary.remove(b"Parent");
        // Each page now carries its original attributes; never combine them at the root.
        for key in ["MediaBox", "CropBox", "Resources", "Rotate"] {
            dictionary.remove(key.as_bytes());
        }

        // Set new pages count
        dictionary.set("Count", documents_pages.len() as u32);

        // Set new "Kids" list (collected from documents pages) for "Pages"
        dictionary.set(
            "Kids",
            documents_pages
                    .into_iter()
                    .map(|(object_id, _)| Object::Reference(object_id))
                    .collect::<Vec<_>>(),
        );

        document
                .objects
                .insert(pages_object.0, Object::Dictionary(dictionary));
    }

    // Build a new "Catalog" with updated fields
    if let Ok(dictionary) = catalog_object.1.as_dict() {
        let mut dictionary = dictionary.clone();
        dictionary.set("Pages", pages_object.0);
        dictionary.remove(b"Outlines"); // Outlines not supported in merged PDFs

        document
                .objects
                .insert(catalog_object.0, Object::Dictionary(dictionary));
    }

    document.trailer.set("Root", catalog_object.0);

    // Update the max internal ID as wasn't updated before due to direct objects insertion
    document.max_id = document.objects.len() as u32;

    // Reorder all new Document objects
    document.renumber_objects();

    // Set any Bookmarks to the First child if they are not set to a page
    document.adjust_zero_pages();

    // Set all bookmarks to the PDF Object tree then set the Outlines to the Bookmark content map.
    if let Some(n) = document.build_outline() {
        if let Ok(dict) = document.catalog_mut() {
            dict.set("Outlines", Object::Reference(n));
        }
    }

    document.compress();

    // Save the merged PDF.
    match document.save(save_path) {
        Ok(out) => Some(document),
        Err(err) => {
            println!("Error saving: {:?}", err);
            None
        }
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

                                let doc = merge(input_file_paths.clone(), final_file_handle.into());

                                println!("document - {:?}", doc);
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