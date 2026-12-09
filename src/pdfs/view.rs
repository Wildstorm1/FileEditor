/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use super::document_reader::{ DocumentReader };
use super::document_writer::{ DocumentWriter };
use super::utils::{ DocumentUtils };
use std::collections::{ BTreeMap };
use lopdf::{ ObjectId };
use std::fmt::{ Display, Formatter };
use std::error::Error;

#[derive(Debug)]
pub struct ViewError {}

impl Display for ViewError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "error with pdf view")
    }
}

impl Error for ViewError {}

pub type ReaderId = u32;
pub type ViewObjectId = (ReaderId, ObjectId);

#[derive(Debug)]
pub struct View<R: DocumentReader> {
    readers: Vec<R>,
    pages: Vec<ViewObjectId>,
    relocation_table: BTreeMap<ViewObjectId, ObjectId>,
}

impl <R: DocumentReader> View<R> {
    /*
     * @param document - the document reader to use to build metadata representations with\
     * @return a new view, a collection of data representing the PDF file
     */
    pub fn new(document: R) -> Result<Self, ViewError> {
        let pages = DocumentUtils::traverse_page_tree_page_order(&document)
            .map_err(|err| {
                println!("Error fetching page tree root {:?}", err);
                ViewError {}
            })?;

        let pages = pages.iter().map(|offset| {
            (0, *offset)
        }).collect();

        let mut reloc_table = BTreeMap::new();

        document.iter().enumerate().for_each(|(index, offset)| {
            reloc_table.insert((0, *offset), (index as u32 + 1, 0)); // TODO: Figure out valid range
        });

        Ok(Self {
            readers: vec![document],
            pages: pages,
            relocation_table: reloc_table,
        })
    }

    /*
     * @param writer - the writer to flush the view to, copying data from underlying readers\
     * @return ok if successful otherwise an error
     */
    pub fn write_to<W: DocumentWriter>(&self, mut writer: W) -> Result<(), ViewError> {
        // ... code ... //
        writer.finish().map_err(|err| {
            println!("Error fetching page tree root {:?}", err);
            ViewError {}
        })
    }
}