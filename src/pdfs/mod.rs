/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

mod document_reader;
mod in_memory_reader;
mod utils;
mod view;

pub use in_memory_reader::{ InMemoryReader };
pub use view::{ View, ViewError };