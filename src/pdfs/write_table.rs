/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use super::datatypes::{ ReaderObjectId };
use std::collections::{ HashMap };

/// A write table caches whether a particular object has been written\
/// to file or not
#[derive(Debug)]
pub struct WriteTable {
    writings: HashMap<ReaderObjectId, bool>,
}

impl WriteTable {
    /// @return a new write table
    pub fn new() -> Self {
        Self {
            writings: HashMap::new(),
        }
    }

    /// @param offset - the offset to see if it is written\
    /// @return true if the offset has been written, false if the offset\
    /// has not been written
    pub fn is_written(&self, offset: ReaderObjectId) -> bool {
        match self.writings.get(&offset) {
            Some(value) => *value,
            None => false,
        }
    }

    /// Sets the given offset to have be written\
    /// @param offset - the offset to set to being written
    pub fn set_written(&mut self, offset: ReaderObjectId) {
        self.writings.insert(offset, true);
    }
}