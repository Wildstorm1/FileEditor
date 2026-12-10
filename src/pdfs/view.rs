/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use super::write_table::{ WriteTable };
use super::relocation_table::{ RelocationTable };
use super::document_reader::{ DocumentReader };
use super::document_writer::{ DocumentWriter };
use super::datatypes::{ ReaderObjectId };
use super::utils::{ DocumentUtils };
use lopdf::{ Dictionary, Object };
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
        // Remap everything to begin after the root objects
        self.relocation_table.remap_from_base((3, 0));
        let mut write_table = WriteTable::new();

        let mut trailer = Dictionary::new();
        trailer.set(b"Root", Object::Reference((1, 0)));
        writer.write_trailer(trailer)?;

        // Create a catalog object, which contains document structure
        let mut catalog = Dictionary::new();
        catalog.set(b"Type", Object::Name(b"Catalog".to_vec()));
        catalog.set(b"Pages", Object::Reference((2, 0)));
        writer.write_object((1, 0), catalog)?;

        // Write in the page tree, which can just by a single node
        let mut pages_root = Dictionary::new();
        pages_root.set(b"Type", Object::Name(b"Pages".to_vec()));
        pages_root.set(b"Count", Object::Integer(self.pages.len() as i64));
        pages_root.set(b"Kids", Object::Array(
            self.pages.iter().map(|page_offset| {
                Object::Reference(self.relocation_table.get(*page_offset).unwrap())
            }).collect()
        ));
        writer.write_object((2, 0), pages_root)?;

        for page_offset in self.pages {
            DocumentUtils::write_page(
                &mut self.relocation_table,
                &mut write_table, 
                &mut writer,
                &self.readers[0],
                page_offset,
                (2, 0),
            )?;            
        }

        writer.finish().map_err(|err| {
            println!("Error fetching page tree root {:?}", err);
            ViewError {}
        })
    }
}