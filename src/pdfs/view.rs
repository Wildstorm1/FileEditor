/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use super::relocation_table::{ RelocationTable };
use super::document_reader::{ DocumentReader };
use super::document_writer::{ DocumentWriter };
use super::datatypes::{ ReaderObjectId };
use super::utils::{ DocumentUtils };
use std::collections::{ BTreeMap };
use lopdf::{ Dictionary, Object, ObjectId };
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

impl From<lopdf::Error> for ViewError {
    fn from(err: lopdf::Error) -> Self {
        ViewError {}
    }
}

#[derive(Debug)]
pub struct View<R: DocumentReader> {
    readers: Vec<R>,
    pages: Vec<ReaderObjectId>,
    relocation_table: RelocationTable,
}

impl <R: DocumentReader> View<R> {
    /// @param document - the document reader to use to build metadata representations with\
    /// @return a new view, a collection of data representing the PDF file
    pub fn new(document: R) -> Result<Self, ViewError> {
        let pages = DocumentUtils::traverse_page_tree_page_order(&document)
            .map_err(|err| {
                println!("Error fetching page tree root {:?}", err);
                ViewError {}
            })?;

        let mut reloc_table = RelocationTable::new((1, 0));
        let mut page_list = vec![];

        for page in pages {
            let reader_page = (0, page);
            DocumentUtils::index_references(&mut reloc_table, &document, reader_page)?;
            page_list.push(reader_page);
        };

        Ok(Self {
            readers: vec![document],
            pages: page_list,
            relocation_table: reloc_table,
        })
    }

    /// @param writer - the writer to flush the view to, copying data from underlying readers\
    /// @return ok if successful otherwise an error
    pub fn write_to<W: DocumentWriter>(mut self, mut writer: W) -> Result<(), ViewError> {
        let mut trailer = Dictionary::new();
        trailer.set(b"Root", Object::Reference((1, 0)));
        writer.write_trailer(trailer)?;

        // Create a catalog object, which contains document structure
        let mut catalog = Dictionary::new();
        catalog.set(b"Type", Object::Name(b"Catalog".to_vec()));
        catalog.set(b"Pages", Object::Reference((2, 0)));
        writer.write_object((1, 0), catalog)?;

        // Create a root pages object, which is the root of the page tree
        let mut pages_root = Dictionary::new();
        pages_root.set(b"Type", Object::Name(b"Pages".to_vec()));
        pages_root.set(b"Count", Object::Integer(1));
        pages_root.set(b"Kids", Object::Array(vec![Object::Reference((3, 0))]));
        writer.write_object((2, 0), pages_root)?;

        // Remap everything to begin after the root objects
        self.relocation_table.remap_from_base((3, 0));

        let mut blank_page = Dictionary::new();
        blank_page.set(b"Type", Object::Name(b"Page".to_vec()));
        blank_page.set(b"Parent", Object::Reference((2, 0)));
        blank_page.set(b"Resources", Object::Dictionary(Dictionary::new()));
        blank_page.set(b"MediaBox", Object::Array(vec![ Object::Integer(0), Object::Integer(0), Object::Integer(612), Object::Integer(792) ]));
        writer.write_object((3, 0), blank_page)?;

        // Its assumed the relocation table includes all referenced keys for all pages

        /*
        for i in 0..self.pages.len() {
            let page = self.pages[i];
            let page_object = self.readers[page.0].read_object(page.1)?;

            println!("Page {} - {:?} - {:?}", i, page, page_object);
        }
        */

        writer.finish().map_err(|err| {
            println!("Error fetching page tree root {:?}", err);
            ViewError {}
        })
    }
}