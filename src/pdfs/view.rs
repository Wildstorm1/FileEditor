/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use crate::pdfs::page_tree::PageTree;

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
    pub fn new_from_reader(document: R) -> Result<Self, ViewError> {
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
        // TODO: Pages need to inherit any data from their page trees before ripping everything apart

        // Remap everything to begin after the root objects
        // We know we write the catalog at (1, 0), so everything should go after that
        self.relocation_table.remap_from_base((2, 0));
        let mut write_table = WriteTable::new();

        // Create a page tree for the pages we have
        let page_tree = PageTree::from_array(
            self.pages.clone(),
            &mut self.relocation_table,
            self.readers.len(),
        );

        // Write the page tree, and along with it the whole document
        let root_offset = DocumentUtils::write_page_tree(
            &mut self.relocation_table,
            &mut write_table,
            &mut writer,
            &self.readers,
            page_tree
        )?;

        let mut trailer = Dictionary::new();
        trailer.set(b"Root", Object::Reference((1, 0)));
        writer.write_trailer(trailer)?;

        // Create a catalog object, which contains document structure
        let mut catalog = Dictionary::new();
        catalog.set(b"Type", Object::Name(b"Catalog".to_vec()));
        catalog.set(b"Pages", Object::Reference(root_offset));
        writer.write_object((1, 0), catalog)?;

        writer.finish().map_err(|err| {
            println!("Error fetching page tree root {:?}", err);
            ViewError {}
        })
    }

    /// Merges the given views together in the given order\
    /// @param views - the individual pdf views to merge together\
    /// @requires length of views to be larger than 1
    pub fn merge(views: Vec<Self>) -> Self {
        debug_assert!(views.len() >= 1);

        let mut merged_view = Self {
            readers: vec![],
            pages: vec![],
            relocation_table: RelocationTable::new((1, 0)),
        };

        for mut view in views {
            // Relocate the new view's readers by the new number of readers
            let new_reader_base = merged_view.readers.len();
            view.relocation_table.remap_reader_ids(new_reader_base);

            // Relocate all objects in the old view to the new view
            for (key, _) in view.relocation_table.iter() {
                merged_view.relocation_table.insert(key);
            }

            // Push readers for the old view onto the new view
            for reader in view.readers {
                merged_view.readers.push(reader);
            }

            // Push pages onto the pages array, renumbering the reader to point to
            // its new index
            for page in view.pages {
                merged_view.pages.push((page.0 + new_reader_base, page.1));
            }
        }

        merged_view
    }
}