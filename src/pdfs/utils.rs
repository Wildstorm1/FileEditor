/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use super::document_reader::{ DocumentReader };
use super::view::{ ReaderId, ViewObjectId };
use std::collections::{ BTreeMap, HashSet };
use lopdf::{ ObjectId, Error };

pub struct DocumentUtils {}

impl DocumentUtils {
    /*
     * @param reader - the file reader to read the file from\
     * @return the object_id of the PDF catalog
     */
    pub fn fetch_catalog_offset<R: DocumentReader>(
        reader: &R,
    ) -> Result<ObjectId, Error> {
        let trailer = reader.read_trailer()?;

        match trailer.get(b"Root") {
            Ok(root) => root.as_reference(),
            Err(err) => Err(err),
        }
    }

    /*
     * @param reader - the file reader to read the file from\
     * @return the object_id of the PDF page tree
     */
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

    /*
     * @param reader - the file reader to read the file from\
     * @return a list of page offsets in the order the pages appear to a user
     */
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
}