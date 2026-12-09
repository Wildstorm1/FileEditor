/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use lopdf::{ Dictionary, Error, Object, ObjectId };

pub trait DocumentReader {
    fn read_object(&self, object_id: ObjectId) -> Result<&Object, Error>;

    fn read_trailer(&self) -> Result<Dictionary, Error>;

    fn iter(&self) -> impl Iterator<Item = &ObjectId>;
}