/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use super::document_reader::{ DocumentReader };
use lopdf::{ Dictionary, Document, Error, Object, ObjectId };
use std::path::{ Path };

#[derive(Debug)]
pub struct InMemoryReader {
    document: Document,
}

impl InMemoryReader {
    pub fn new<P>(path: P) -> Result<Self, Error>
        where P: AsRef<Path>
    {
        Ok(
            Self {
                document: Document::load(path)?,
            }
        )
    }
}

impl DocumentReader for InMemoryReader {
    fn read_object(&self, object_id: ObjectId) -> Result<Object, Error> {
        self.document.get_object(object_id).map(|object| object.clone())
    }

    fn read_trailer(&self) -> Result<Dictionary, Error> {
        Ok(self.document.trailer.clone())
    }

    fn iter(&self) -> impl Iterator<Item = ObjectId> {
        self.document.objects.keys().map(|key| { *key })
    }
}