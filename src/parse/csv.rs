use std::path::Path;

use super::{ParseError, Parser, Result};
use crate::model::Book;

pub struct CsvParser {
    delimiter: u8,
    has_header: bool,
}

impl CsvParser {
    pub fn new() -> Self {
        Self {
            delimiter: b',',
            has_header: true,
        }
    }

    pub fn with_delimiter(mut self, delimiter: u8) -> Self {
        self.delimiter = delimiter;
        self
    }

    pub fn tsv() -> Self {
        Self {
            delimiter: b'\t',
            has_header: true,
        }
    }

    pub fn without_header(mut self) -> Self {
        self.has_header = false;
        self
    }
}

impl Default for CsvParser {
    fn default() -> Self {
        Self::new()
    }
}

impl Parser for CsvParser {
    fn parse_file(&self, path: &Path) -> Result<Book> {
        // TODO: Implement CSV parsing for specific formats (MorphGNT, OpenGNT, etc.)
        // Each source has a different CSV structure, so we'll need format-specific parsers
        Err(ParseError::InvalidFormat(format!(
            "CSV parsing not yet implemented for {:?}",
            path
        )))
    }

    fn parse_directory(&self, path: &Path) -> Result<Vec<Book>> {
        let mut books = Vec::new();

        for entry in std::fs::read_dir(path)? {
            let entry = entry?;
            let file_path = entry.path();

            let is_csv = file_path
                .extension()
                .map_or(false, |ext| ext == "csv" || ext == "tsv" || ext == "txt");

            if is_csv {
                match self.parse_file(&file_path) {
                    Ok(book) => books.push(book),
                    Err(e) => {
                        tracing::warn!("Failed to parse {:?}: {}", file_path, e);
                    }
                }
            }
        }

        Ok(books)
    }
}
