/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use lopdf::{ Dictionary, Error, Object, ObjectId };

pub trait DocumentReader {
    /*
     * @param object_id - the id of the object to read from PDF\
     * @return the resulting object read from file or error if none found
     */
    fn read_object(&self, object_id: ObjectId) -> Result<&Object, Error>;

    /*
     * @return the trailer of the PDF file
     */
    fn read_trailer(&self) -> Result<Dictionary, Error>;

    /*
     * @return an iterator over all object keys in the PDF
     */
    fn iter(&self) -> impl Iterator<Item = &ObjectId>;
}