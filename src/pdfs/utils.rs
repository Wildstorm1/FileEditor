/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use super::relocation_table::{ RelocationTable };
use super::document_reader::{ DocumentReader };
use super::document_writer::{ DocumentWriter };
use super::write_table::{ WriteTable };
use super::datatypes::{ ReaderId, ReaderObjectId };
use super::page_tree::{ PageTree, PageTreeItem };
use std::collections::{ HashSet };
use lopdf::{ Dictionary, ObjectId, Error, Object };

pub struct DocumentUtils {}

impl DocumentUtils {
    /// @param reader - the file reader to read the file from\
    /// @return the object_id of the PDF catalog
    pub fn fetch_catalog_offset<R: DocumentReader>(
        reader: &R,
    ) -> Result<ObjectId, Error> {
        let trailer = reader.read_trailer()?;

        match trailer.get(b"Root") {
            Ok(root) => root.as_reference(),
            Err(err) => Err(err),
        }
    }

    /// @param reader - the file reader to read the file from\
    /// @return the object_id of the PDF page tree
    pub fn fetch_page_tree_root_offset<R: DocumentReader>(
        reader: &R,
    ) -> Result<ObjectId, Error> {
        let catalog_offset = DocumentUtils::fetch_catalog_offset(reader)?;
        let catalog = reader.read_object(catalog_offset)?;

        match catalog.as_dict()?.get(b"Pages") {
            Ok(page_table) => page_table.as_reference(),
            Err(err) => Err(err),
        }
    }

    /// @param reader - the file reader to read the file from\
    /// @return a list of page offsets in the order the pages appear to a user
    pub fn traverse_page_tree_page_order<R: DocumentReader>(
        reader: &R,
    ) -> Result<Vec<ObjectId>, Error> {
        let page_tree_root = DocumentUtils::fetch_page_tree_root_offset(reader)?;
        let mut traverse = vec![];

        let mut visited = HashSet::new();
        let mut stack = vec![ page_tree_root ];

        while !stack.is_empty() {
            let tree_node_offset = stack.pop().unwrap();
            let tree_node = reader.read_object(tree_node_offset)?;
            let tree_node_dict = tree_node.as_dict()?;

            if visited.contains(&tree_node_offset) {
                return Err(Error::ReferenceCycle(tree_node_offset));
            }

            visited.insert(tree_node_offset);

            // Check if the node is a leaf (ie, is a Page)
            if tree_node_dict.get(b"Type")?.as_name()? == b"Page" {
                traverse.push(tree_node_offset);
            } else {
                let kids = tree_node_dict.get(b"Kids")?.as_array()?;

                for kid_i in (0..kids.len()).rev() {
                    stack.push(kids[kid_i].as_reference()?);
                }
            }
        }

        return Ok(traverse);
    }

    /// Function will clone the given object, crawling through it replacing\
    /// all references with their relocated reference stored in the given\
    /// relocation table. The function assumes all necessary references have\
    /// been inserted into the table for translation
    /// 
    /// @param relocation - a relocation table to reference\
    /// @param reader_id - the id of the reader this object is from\
    /// @param object - the object which needs its references relocated\
    /// @return a copy of the object with its references relocated\
    /// @panics if a reference in the object is not in the relocation table
    pub fn relocate_object(
        relocation: &RelocationTable,
        reader_id: ReaderId,
        object: &Object,
    ) -> Object {
        let mut root = object.clone();
        let mut stack = vec![&mut root];

        while !stack.is_empty() {
            let current = stack.pop().unwrap();

            match current {
                Object::Dictionary(dict) => {
                    for (_, val) in dict.iter_mut() {
                        stack.push(val);
                    }
                }
                Object::Stream(stream) => {
                    for (_, val) in stream.dict.iter_mut() {
                        stack.push(val);
                    }
                }
                Object::Array(array) => {
                    for item in array.iter_mut() {
                        stack.push(item);
                    }
                }
                Object::Reference(reference) => {
                    let reader_offset = (reader_id, *reference);
                    *reference = relocation.get(reader_offset).unwrap();
                }
                _ => {}
            }
        }

        root
    }

    /// Function will search through the given object, scraping out and returning
    /// all references
    /// 
    /// @param object - the object to return references from
    /// @return a list of references found in the object
    pub fn scrape_references(
        object: &Object,
    ) -> Vec<ObjectId> {
        let mut stack = vec![object];
        let mut references = vec![];

        while !stack.is_empty() {
            let current = stack.pop().unwrap();

            match current {
                Object::Dictionary(dict) => {
                    for (_, val) in dict.iter() {
                        stack.push(val);
                    }
                }
                Object::Stream(stream) => {
                    for (_, val) in stream.dict.iter() {
                        stack.push(val);
                    }
                }
                Object::Array(array) => {
                    for item in array.iter() {
                        stack.push(item);
                    }
                }
                Object::Reference(reference) => {
                    references.push(*reference);
                }
                _ => {}
            }
        }

        references
    }

    /// Function will crawl through the object graph rooted at the given object\
    /// storing all references in the given relocation table. Note - it is assumed\
    /// if a key appears in the relocation table, it has already been explored and\
    /// all children are already in the table. Thus, if the root object has already\
    /// been indexed, it will not be indexed again
    /// 
    /// @param relocation - the relocation table to insert discovered references into\
    /// @param reader - the reader to read objects with\
    /// @param root - the id of the root object to begin crawling at\
    /// @return ok if the crawl was successful, error otherwise
    pub fn index_references<R: DocumentReader>(
        relocation: &mut RelocationTable,
        reader: &R,
        root: ReaderObjectId,
    ) -> Result<(), Error> {
        if relocation.contains_key(root) {
            return Ok(());
        }

        let mut stack = vec![root];
        relocation.insert(root);

        while !stack.is_empty() {
            let current_id = stack.pop().unwrap();
            let current_object = reader.read_object(current_id.1)?;
            let object_references = Self::scrape_references(&current_object);

            for reference in object_references {
                let rooted_reference = (root.0, reference);

                if !relocation.contains_key(rooted_reference) {
                    stack.push(rooted_reference);
                    relocation.insert(rooted_reference);
                }
            }
        }

        Ok(())
    }

    /// Function will crawl through the object graph of the given object and\
    /// write them all to their new locations. If an object has already been written\
    /// then it is skipped. This can happen when multiple objects share the same\
    /// underlying properties, say an image. Assumes the relocation table contains\
    /// all references for reachable objects
    /// 
    /// You should be careful what you call this function on. Be careful not to write\
    /// pages using this function for example, as it will also write every other object\
    /// via crawling through the page tree
    /// 
    /// You should also note that objects for each reader are isolated graphs\
    /// as pointers from each reader point to objects only within that reader
    /// 
    /// @param relocation - the relocation table to translate references with\
    /// @param written - a table which tracks what objects have already been written\
    /// @param writer - a writable connection to a PDF\
    /// @param reader - the reader to read objects with\
    /// @param root - the id of the root object to begin crawling at\
    /// @return ok if the crawl was successful, error otherwise
    pub fn write_recursive<W: DocumentWriter, R: DocumentReader>(
        relocation: &mut RelocationTable,
        written: &mut WriteTable,
        writer: &mut W,
        reader: &R,
        root: ReaderObjectId,
    ) -> Result<(), Error> {
        if written.is_written(root) {
            return Ok(());
        }

        let mut stack = vec![root];
        written.set_written(root);

        while !stack.is_empty() {
            // Load in the current object
            let current_id = stack.pop().unwrap();
            let current_object = reader.read_object(current_id.1)?;

            // Translate it into a relocated object and write it
            let relocated_object = Self::relocate_object(relocation, current_id.0, &current_object);
            let relocated_offset = relocation.get(current_id).ok_or(Error::ObjectIdMismatch)?;
            writer.write_object(relocated_offset, relocated_object)?;

            // Explore the old object to also write its dependencies
            let current_references = Self::scrape_references(&current_object);

            for reference in current_references {
                let rooted_reference = (root.0, reference);

                if !written.is_written(rooted_reference) {
                    stack.push(rooted_reference);
                    written.set_written(rooted_reference);
                }
            }
        }

        Ok(())
    }

    /// Special function used to write a page to the writer\
    /// this is necessary because writing with write_recursive will\
    /// copy the whole old page-table. The page to be written will point\
    /// to the given parent node
    /// 
    /// @param relocation - the relocation table to translate references with\
    /// @param written - a table which tracks what objects have already been written\
    /// @param writer - a writable connection to a PDF\
    /// @param reader - the reader to read objects with\
    /// @param root - the id of the root page object to begin crawling at\
    /// @param parent - the id of the parent node in the page tree to point this page at\
    /// @return ok if the crawl was successful, error otherwise
    pub fn write_page<W: DocumentWriter, R: DocumentReader>(
        relocation: &mut RelocationTable,
        written: &mut WriteTable,
        writer: &mut W,
        reader: &R,
        root: ReaderObjectId,
        parent: ObjectId,
    ) -> Result<(), Error> {
        if written.is_written(root) {
            return Ok(());
        }

        // Read the page, relocate it, and replace its parent pointer with the new value
        let page = reader.read_object(root.1)?;
        let old_parent = page.as_dict()?.get(b"Parent")?.as_reference()?;

        let mut relocated_page = Self::relocate_object(relocation, root.0, &page);
        let page_dictionary = relocated_page.as_dict_mut()?;
        page_dictionary.set(b"Parent", Object::Reference(parent));

        // Write the relocated page
        let page_relocation = relocation.get(root).ok_or(Error::ObjectIdMismatch)?;
        writer.write_object(page_relocation, relocated_page)?;

        // Scrape out the dependencies and write each one of them, skipping the parent reference
        let dependency_references = Self::scrape_references(&page);

        for reference in dependency_references {
            if reference != old_parent {
                Self::write_recursive(relocation, written, writer, reader, (root.0, reference))?;
            }
        }

        Ok(())
    }

    /// Writes the whole of a document starting at the root of its page tree.\
    /// 
    /// @param relocation - the relocation table to translate references with\
    /// @param written - a table which tracks what objects have already been written\
    /// @param writer - a writable connection to a PDF\
    /// @param readers - the readers to read objects with\
    /// @param page_tree - the page tree which should be crawled and written to writer\
    /// @return the offset of the root if the crawl was successful, error otherwise
    pub fn write_page_tree<W: DocumentWriter, R: DocumentReader>(
        relocation: &mut RelocationTable,
        written: &mut WriteTable,
        writer: &mut W,
        readers: &Vec<R>,
        page_tree: PageTree,
    ) -> Result<ObjectId, Error> {
        // We know a page tree must have at-least one root node, so this will be overwritten
        let mut root_id = (0, 0);

        let nodes = page_tree.iter_nodes(relocation)
            .collect::<Vec<_>>();

        for node in nodes {
            match node {
                PageTreeItem::Pages(pages) => {
                    let mut pages_object = Dictionary::new();
                    pages_object.set(b"Type", Object::Name(b"Pages".to_vec()));
                    pages_object.set(b"Count", Object::Integer(pages.count as i64));
                    pages_object.set(b"Kids", Object::Array(
                        pages.kids.iter().map(|page_offset| {
                            Object::Reference(*page_offset)
                        }).collect()
                    ));

                    if pages.parent.is_none() {
                        root_id = pages.location;
                    } else {
                        pages_object.set(b"Parent", Object::Reference(pages.parent.unwrap()));
                    }

                    writer.write_object(pages.location, pages_object)?;
                },
                PageTreeItem::Page(page) => {
                    let page_offset = page.data_node;

                    Self::write_page(
                        relocation,
                        written,
                        writer,
                        &readers[page_offset.0],
                        page_offset,
                        page.parent,
                    )?;
                }
            }
        }

        Ok(root_id)
    }
}