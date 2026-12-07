/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OpenPageEvent {
    Home,
    Explore,
    Settings,
    MergePDF,
    SplitPDF,
    CompressPDF,
}