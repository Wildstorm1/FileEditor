/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use lopdf::{ Error, Object, ObjectId, Dictionary };

pub trait DocumentWriter {
    /*
     * @param object_id - the id of the object to write into the PDF\
     * @param object - the object data to write alongside the id into the PDF\
     * @return ok if successful, or error otherwise\
     * @requires object_id to not already be written previously
     */
    fn write_object<T: Into<Object>>(&mut self, object_id: ObjectId, object: T) -> Result<(), Error>;

    /*
     * @param dictionary - the dictionary to write as the file trailer\
     * @return ok if successful, or error otherwise
     */
    fn write_trailer(&mut self, dictionary: Dictionary) -> Result<(), Error>;

    /*
     * @return ok if the writer finished successfully, error otherwise
     */
    fn finish(self) -> Result<(), Error>;
}