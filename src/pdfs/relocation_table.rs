/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use super::datatypes::{ ReaderObjectId, ReaderId };
use std::collections::{ HashMap };
use lopdf::{ ObjectId };

/// A relocation table is used to map all old file objects to their new\
/// locations
#[derive(Debug)]
pub struct RelocationTable {
    relocations: HashMap<ReaderObjectId, ObjectId>,
    current_offset: ObjectId,
    base_offset: ObjectId,
}

impl RelocationTable {
    /// @param base_offset - A base object to start enumerating from. All\
    /// relocations will be relative to this address\
    /// @return the new relocation table\
    /// @requires base_offset generation to be 0 and at-least index 1
    pub fn new(base_offset: ObjectId) -> Self {
        debug_assert!(base_offset.1 == 0);
        debug_assert!(base_offset.0 != 0);

        // PDF spec reservers (0, 0) as special
        Self {
            relocations: HashMap::new(),
            current_offset: (1, 0),
            base_offset: base_offset,
        }
    }

    /// @param offset - An offset to search for in the table\
    /// @return true if the table has a mapping for offset, false otherwise
    #[inline]
    pub fn contains_key(&self, offset: ReaderObjectId) -> bool {
        self.relocations.contains_key(&offset)
    }

    /// @param offset - the offset to get a relocation of\
    /// @return the remapped location of the given offset, or none if no mapping exists
    #[inline]
    pub fn get(&self, offset: ReaderObjectId) -> Option<ObjectId> {
        match self.relocations.get(&offset) {
            Some(value) => Some(
                (value.0 + self.base_offset.0, value.1)
            ),
            None => None,
        }
    }

    /// Inserts the given offset into the table, assigning it a new relocation\
    /// @param offset - the offset to relocate\
    /// @requires offset is not (x, (0, y)), as this is reserved in the PDF spec
    #[inline]
    pub fn insert(&mut self, offset: ReaderObjectId) {
        debug_assert!(offset.1.0 != 0);
        self.relocations.insert(offset, self.current_offset);
        self.current_offset = (self.current_offset.0 + 1, self.current_offset.1);
    }

    /// Shifts reader id's by the given amount\
    /// @param shift_by - the amount to shift reader ids by\
    /// @effects changes the reader id of each key in the relocation table by the amount
    #[inline]
    pub fn remap_reader_ids(&mut self, shift_by: ReaderId) {
        let mut rebased = HashMap::new();

        for (key, value) in self.iter() {
            rebased.insert((key.0 + shift_by, key.1), value);
        }

        self.relocations = rebased;
    }

    /// Remaps all relocations in the table to begin at base\
    /// @param offset - A base object to start enumeration from\
    /// @requires offset generation to be 0 and at-least index 1
    #[inline]
    pub fn remap_from_base(&mut self, offset: ObjectId) {
        debug_assert!(offset.1 == 0);
        debug_assert!(offset.0 != 0);

        self.base_offset = offset;
    }

    /// @return the base offset all id's in this table are relative to
    #[inline]
    pub fn base_offset(&self) -> ObjectId {
        self.base_offset
    }

    /// @return an iterator over each of the relocations in the table\
    /// the order of the iterated relocations is arbitrary
    pub fn iter(&self) -> impl Iterator<Item = (ReaderObjectId, ObjectId)> {
        self.relocations.iter().into_iter().map(|(key, value)| {
            (*key, (value.0 + self.base_offset.0, value.1))
        })
    }

    /// @return an iterator over each of the relocated values in the table\
    /// the order of the iterated relocations is arbitrary
    pub fn values(&self) -> impl Iterator<Item = ObjectId> {
        self.relocations.values().into_iter().map(|value| {
            (value.0 + self.base_offset.0, value.1)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_table_empty_iterator() {
        let table = RelocationTable::new((1, 0));

        assert_eq!(table.iter().count(), 0);
    }

    #[test]
    fn new_table_empty_values() {
        let table = RelocationTable::new((1, 0));

        assert_eq!(table.values().count(), 0);
    }

    #[test]
    fn inserted_item_is_contained() {
        let mut table = RelocationTable::new((10, 0));
        let offset = (0, (1, 0));
        table.insert(offset);

        assert!(table.contains_key(offset));
    }

    #[test]
    fn inserted_item_get_returns_some() {
        let mut table = RelocationTable::new((10, 0));
        let offset = (0, (1, 0));
        table.insert(offset);

        assert!(table.get(offset).is_some());
    }

    #[test]
    fn inserted_item_is_relative_to_base() {
        let mut table = RelocationTable::new((10, 0));
        let offset = (0, (1, 0));
        table.insert(offset);

        assert!(table.get(offset).is_some());
        assert_eq!(table.get(offset).unwrap(), (11, 0));
    }

    #[test]
    fn rebasing_returns_items_relative_to_base() {
        let mut table = RelocationTable::new((10, 0));
        let offset = (0, (1, 0));
        table.insert(offset);
        table.remap_from_base((20, 0));

        assert!(table.get(offset).is_some());
        assert_eq!(table.get(offset).unwrap(), (21, 0));
    }

    #[test]
    fn iter_returns_items_relative_to_base() {
        let mut table = RelocationTable::new((1, 0));

        for i in 1..20 {
            table.insert((i as usize, (i, 0)));
        }

        table.remap_from_base((20, 0));

        table.iter().for_each(|(key, value)| {
            assert_eq!(key.0 as u32, key.1.0);
            assert_eq!(key.1.1, 0);
            assert_eq!(value.1, 0);
            assert!(value.0 > 20);
        });
    }

    #[test]
    fn values_returns_items_relative_to_base() {
        let mut table = RelocationTable::new((1, 0));

        for i in 1..20 {
            table.insert((i as usize, (i, 0)));
        }

        table.remap_from_base((20, 0));

        table.values().for_each(|value| {
            assert_eq!(value.1, 0);
            assert!(value.0 > 20);
        });
    }
}