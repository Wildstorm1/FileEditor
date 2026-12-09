/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use super::document_writer::{ DocumentWriter };
use lopdf::{ Document, Error, Object, ObjectId, Dictionary };
use std::path::{ Path, PathBuf };

#[derive(Debug)]
pub struct InMemoryWriter {
    file_path: PathBuf,
    document: Document,
}

impl InMemoryWriter {
    pub fn new<P>(path: P) -> Result<Self, Error> 
        where P: AsRef<Path>
    {
        Ok(
            Self {
                file_path: path.as_ref().to_path_buf(),
                document: Document::with_version("1.5"),
            }
        )
    }
}

impl DocumentWriter for InMemoryWriter {
    fn write_object<T: Into<Object>>(&mut self, object_id: ObjectId, object: T) -> Result<(), Error> {
        Ok(self.document.set_object(object_id, object))
    }

    fn write_trailer(&mut self, dictionary: Dictionary) -> Result<(), Error> {
        self.document.trailer = dictionary;
        Ok(())
    }

    fn finish(mut self) -> Result<(), Error> {
        self.document.max_id = self.document.objects.len() as u32;

        println!("document - {:?}", self.document);

        match self.document.save(self.file_path) {
            Ok(_out) => {
                Ok(())
            },
            Err(err) => {
                println!("Error saving pdf: {:?}", err);
                Err(Error::IO(err))
            }
        }
    }
}