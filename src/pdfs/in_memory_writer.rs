/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use super::document_writer::{ DocumentWriter };
use lopdf::{ Document, Error, Object, ObjectId, Dictionary };
use std::io::Write;

#[derive(Debug)]
pub struct InMemoryWriter<W: Write> {
    destination: W,
    document: Document,
}

impl <W: Write> InMemoryWriter<W> {
    pub fn new(destination: W) -> Self {
        Self {
            destination: destination,
            document: Document::with_version("2.0"),
        }
    }
}

impl <W: Write> DocumentWriter for InMemoryWriter<W> {
    fn write_object<T: Into<Object>>(&mut self, object_id: ObjectId, object: T) -> Result<(), Error> {
        Ok(self.document.set_object(object_id, object))
    }

    fn write_trailer(&mut self, dictionary: Dictionary) -> Result<(), Error> {
        self.document.trailer = dictionary;
        Ok(())
    }

    fn finish(mut self) -> Result<(), Error> {
        // It is very important that the max_id is correct, since the trailer will be
        // written after as another object which you do not want to collide with another existing
        // value
        let last_object_id = match self.document.objects.last_entry() {
            Some(item) => Ok(*item.key()),
            None => Err(Error::ObjectIdMismatch),
        }?;

        self.document.max_id = last_object_id.0;

        match self.document.save_to(&mut self.destination) {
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