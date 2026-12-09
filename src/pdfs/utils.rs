/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use crate::pdfs::datatypes::ReaderObjectId;

use super::relocation_table::{ RelocationTable };
use super::document_reader::{ DocumentReader };
use super::datatypes::{ ReaderId };
use std::collections::{ HashSet };
use lopdf::{ ObjectId, Error, Object };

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
            let tree_node = reader.read_object(tree_node_offset)?
                .as_dict()?;

            if visited.contains(&tree_node_offset) {
                return Err(Error::ReferenceCycle(tree_node_offset));
            }

            visited.insert(tree_node_offset);

            // Check if the node is a leaf (ie, is a Page)
            if tree_node.get(b"Type")?.as_name()? == b"Page" {
                traverse.push(tree_node_offset);
            } else {
                let kids = tree_node.get(b"Kids")?.as_array()?;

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
            let object_references = Self::scrape_references(current_object);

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
}