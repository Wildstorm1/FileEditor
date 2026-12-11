/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

mod document_reader;
mod document_writer;
mod in_memory_reader;
mod in_memory_writer;
mod relocation_table;
mod pdf_document;
mod write_table;
mod page_tree;
mod datatypes;
mod utils;

pub use in_memory_writer::{ InMemoryWriter };
pub use in_memory_reader::{ InMemoryReader };
pub use pdf_document::{ PDFDocument, PDFDocumentError };