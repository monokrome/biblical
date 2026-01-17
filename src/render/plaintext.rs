use std::io::Write;

use super::{Renderer, Result};
use crate::model::{Book, Chapter, Verse};

pub struct PlaintextRenderer {
    show_references: bool,
}

impl PlaintextRenderer {
    pub fn new() -> Self {
        Self {
            show_references: true,
        }
    }

    pub fn without_references() -> Self {
        Self {
            show_references: false,
        }
    }
}

impl Default for PlaintextRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl Renderer for PlaintextRenderer {
    fn render_book<W: Write>(&self, book: &Book, writer: &mut W) -> Result<()> {
        writeln!(writer, "{}", book.title)?;
        writeln!(writer)?;

        for chapter in &book.chapters {
            self.render_chapter(chapter, writer)?;
            writeln!(writer)?;
        }

        Ok(())
    }

    fn render_chapter<W: Write>(&self, chapter: &Chapter, writer: &mut W) -> Result<()> {
        writeln!(writer, "Chapter {}", chapter.number)?;
        writeln!(writer)?;

        for verse in &chapter.verses {
            self.render_verse(verse, writer)?;
        }

        Ok(())
    }

    fn render_verse<W: Write>(&self, verse: &Verse, writer: &mut W) -> Result<()> {
        if self.show_references {
            write!(writer, "[{}] ", verse.reference)?;
        }
        writeln!(writer, "{}", verse.plain_text())?;
        Ok(())
    }
}
