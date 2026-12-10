/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use std::collections::VecDeque;
use super::relocation_table::RelocationTable;
use super::datatypes::{ ReaderObjectId, ReaderId };
use lopdf::{ ObjectId, Error };

/* -------------- INTERNAL TYPES -------------- */

#[derive(Debug)]
struct LeafNode {
    parent_reference: Option<ReaderObjectId>,
    node_reference: ReaderObjectId
}

#[derive(Debug)]
struct InternalNode {
    children: Vec<Node>,
    parent_reference: Option<ReaderObjectId>,
    node_reference: ReaderObjectId,
    count: u32,
}

#[derive(Debug)]
enum Node {
    Leaf(LeafNode),
    Internal(InternalNode),
}

impl Node {
    /// Attempts to unwrap the leaf node struct\
    /// @return a pointer to the leaf node, or an error if this is a leaf
    pub fn as_leaf(&self) -> Result<&LeafNode, Error> {
        match self {
            Node::Leaf(leaf) => Ok(leaf),
            Node::Internal(_) => Err(
                Error::DictKey("Invalid attempt to cast internal node".to_owned())
            )
        }
    }

    /// Attempts to unwrap the leaf node struct mutably\
    /// @return a pointer to the leaf node, or an error if this is a leaf
    pub fn as_leaf_mut(&mut self) -> Result<&mut LeafNode, Error> {
        match self {
            Node::Leaf(leaf) => Ok(leaf),
            Node::Internal(_) => Err(
                Error::DictKey("Invalid attempt to cast internal node".to_owned())
            )
        }
    }

    /// Attempts to unwrap the inner node struct\
    /// @return a pointer to the interior node, or error if this is a leaf
    pub fn as_internal(&self) -> Result<&InternalNode, Error> {
        match self {
            Node::Leaf(_) => Err(
                Error::DictKey("Invalid attempt to cast leaf node".to_owned())
            ),
            Node::Internal(internal) => Ok(internal)
        }
    }

    /// Attempts to unwrap the inner node struct mutably\
    /// @return a pointer to the interior node, or error if this is a leaf
    pub fn as_internal_mut(&mut self) -> Result<&mut InternalNode, Error> {
        match self {
            Node::Leaf(_) => Err(
                Error::DictKey("Invalid attempt to cast leaf node".to_owned())
            ),
            Node::Internal(internal) => Ok(internal)
        }
    }

    /// @return the offset this node is stored at internally
    pub fn get_node_offset(&self) -> ReaderObjectId {
        match self {
            Node::Leaf(leaf) => leaf.node_reference,
            Node::Internal(internal) => internal.node_reference,
        }
    }
}

/* -------------- ITERATOR -------------- */

#[derive(Debug)]
pub struct PageObject { 
    pub parent: ObjectId,
    pub data_node: ReaderObjectId,
}

#[derive(Debug)]
pub struct PagesObject {
    pub parent: Option<ObjectId>,
    pub location: ObjectId,
    pub kids: Vec<ObjectId>,
    pub count: u32,
}

#[derive(Debug)]
pub enum PageTreeItem {
    Pages(PagesObject),
    Page(PageObject)
}

pub struct Iter<'a> {
    relocation_table: &'a RelocationTable,
    queue: VecDeque<&'a Node>,
}

impl <'a> Iter<'a> {
    pub fn new(
        relocation_table: &'a RelocationTable,
        page_tree: &'a PageTree,
    ) -> Self {
        let mut deque = VecDeque::new();
        deque.push_back(&page_tree.root);

        Self {
            relocation_table: relocation_table,
            queue: deque,
        }
    }
}

impl <'a> Iterator for Iter<'a> {
    type Item = PageTreeItem;

    fn next(&mut self) -> Option<Self::Item> {
        if self.queue.is_empty() {
            return None;
        }

        let top_node = self.queue.pop_front().unwrap();

        match top_node {
            Node::Internal(data) => {
                let kids = data.children.iter()
                    .map(|child| {
                        let child_node = child.get_node_offset();
                        let child_translation = self.relocation_table.get(child_node).unwrap();

                        self.queue.push_back(child);
                        child_translation
                    })
                    .collect::<Vec<_>>();

                let parent_node = data.parent_reference;
                let parent_translation = match parent_node {
                    Some(node) => Some(self.relocation_table.get(node).unwrap()),
                    None => None,
                };

                let node = data.node_reference;
                let node_translation = self.relocation_table.get(node).unwrap();

                Some(PageTreeItem::Pages(PagesObject {
                    parent: parent_translation,
                    location: node_translation,
                    kids: kids,
                    count: data.count
                }))
            },
            Node::Leaf(data) => {
                let parent_node = data.parent_reference.unwrap();
                let parent_translation = self.relocation_table.get(parent_node).unwrap();

                Some(PageTreeItem::Page(PageObject {
                    parent: parent_translation,
                    data_node: data.node_reference,
                }))
            }
        }
    }
}

/* -------------- DATA STRUCTURE -------------- */

#[derive(Debug)]
pub struct PageTree {
    root: Node,
    reader_id: ReaderId,
}

impl PageTree {
    /// @param relocation_table - table used to store node object id's in\
    /// @param reader_id - the reader space to assign ids under\
    /// @return a zero page page tree
    fn create_zero_page_root(
        relocation_table: &mut RelocationTable,
        reader_id: ReaderId
    ) -> Self {
        let root_object_key = (reader_id, (1, 0));
        relocation_table.insert(root_object_key);

        return Self {
            root: Node::Internal(InternalNode {
                children: vec![],
                parent_reference: None,
                node_reference: root_object_key,
                count: 0,
            }),
            reader_id: reader_id,
        }
    }

    /// @param relocation_table - table used to store node object id's in\
    /// @param reader_id - the reader space to assign ids under\
    /// @param page - the singular page in the page tree\
    /// @return a page tree with a single leaf
    fn create_one_page_root(
        relocation_table: &mut RelocationTable,
        reader_id: ReaderId,
        page: ReaderObjectId
    ) -> Self {
        let root_object_key = (reader_id, (1, 0));
        relocation_table.insert(root_object_key);

        return Self {
            root: Node::Internal(InternalNode {
                children: vec![
                    Node::Leaf(LeafNode {
                        parent_reference: Some(root_object_key),
                        node_reference: page,
                    })
                ],
                parent_reference: None,
                node_reference: root_object_key,
                count: 1,
            }),
            reader_id: reader_id,
        }
    }

    /// @param level_list - a list of nodes which need to be parented under a new tree layer\
    /// @param relocation_table - table used to store node object id's in\
    /// @param reader_id - the reader space to assign ids under\
    /// @param base_id - a count to base generated id's on
    fn merge_nodes(
        level_list: &mut VecDeque<Node>,
        relocation_table: &mut RelocationTable,
        reader_id: ReaderId,
        mut base_id: usize,
    ) {
        let node_count = level_list.len();
        let mut i = 0;

        while i < node_count {
            let node_key = (reader_id, (base_id as u32, 0));
            relocation_table.insert(node_key);
            base_id += 1;

            let mut children = vec![];
            let mut leaf_count = 0;

            for _j in 0..(2.min(node_count - i)) {
                let mut child = level_list.pop_front().unwrap();
                i += 1;

                match child {
                    Node::Internal(ref mut data) => {
                        leaf_count += data.count;
                        data.parent_reference = Some(node_key);
                    },
                    Node::Leaf(ref mut data) => {
                        leaf_count += 1;
                        data.parent_reference = Some(node_key);
                    }
                }

                children.push(child);
            }

            level_list.push_back(Node::Internal(InternalNode {
                children: children,
                parent_reference: None,
                node_reference: node_key,
                count: leaf_count
            }));
        }
    }

    /// @param pages - list of pages which will act as leaves of the page tree\
    /// @param relocation_table - table used to store node object id's in\
    /// @param reader_id - the reader space to assign ids under\
    /// @return a page tree for the given pages
    pub fn from_array(
        pages: Vec<ReaderObjectId>,
        relocation_table: &mut RelocationTable,
        reader_id: ReaderId,
    ) -> Self {
        if pages.len() == 0 {
            return Self::create_zero_page_root(relocation_table, reader_id);
        }

        if pages.len() == 1 {
            return Self::create_one_page_root(relocation_table, reader_id,pages[0]);
        }

        // Convert each page to a leaf node in-order
        let mut level_list = pages.iter().map(|page| {
            Node::Leaf(LeafNode { parent_reference: None, node_reference: *page })
        }).collect::<VecDeque<_>>();

        let mut nodes = 0;

        // Compress pairs of nodes into internal nodes, repeating until only one node is left
        while level_list.len() > 1 {
            Self::merge_nodes(&mut level_list, relocation_table, reader_id, nodes);
            nodes += level_list.len();
        }

        Self {
            root: level_list.pop_front().unwrap(),
            reader_id: reader_id,
        }
    }

    /// @param relocation_table - a table which contains translations for node offsets\
    /// @return an iterator over each of the nodes in the\
    /// page tree, using the relocation table to translate node offsets
    /// @requires the relocation table to contain all nodes of the tree
    pub fn iter_nodes<'a>(
        &'a self,
        relocation_table: &'a RelocationTable
    ) -> Iter<'a> {
        Iter::new(relocation_table, &self)
    }
}