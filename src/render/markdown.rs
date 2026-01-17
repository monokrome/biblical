use std::io::Write;

use super::{Renderer, Result};
use crate::model::{Book, Chapter, Verse};

pub struct MarkdownRenderer {
    include_morphology: bool,
}

impl MarkdownRenderer {
    pub fn new() -> Self {
        Self {
            include_morphology: false,
        }
    }

    pub fn with_morphology() -> Self {
        Self {
            include_morphology: true,
        }
    }
}

impl Default for MarkdownRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl Renderer for MarkdownRenderer {
    fn render_book<W: Write>(&self, book: &Book, writer: &mut W) -> Result<()> {
        writeln!(writer, "# {}", book.title)?;
        writeln!(writer)?;

        for chapter in &book.chapters {
            self.render_chapter(chapter, writer)?;
            writeln!(writer)?;
        }

        Ok(())
    }

    fn render_chapter<W: Write>(&self, chapter: &Chapter, writer: &mut W) -> Result<()> {
        writeln!(writer, "## Chapter {}", chapter.number)?;
        writeln!(writer)?;

        for verse in &chapter.verses {
            self.render_verse(verse, writer)?;
        }

        Ok(())
    }

    fn render_verse<W: Write>(&self, verse: &Verse, writer: &mut W) -> Result<()> {
        write!(writer, "**{}** ", verse.reference.verse)?;

        if self.include_morphology {
            for word in &verse.words {
                if let Some(ref strongs) = word.strongs {
                    write!(writer, "{}[{}] ", word.text, strongs)?;
                } else {
                    write!(writer, "{} ", word.text)?;
                }
            }
        } else {
            write!(writer, "{}", verse.plain_text())?;
        }

        writeln!(writer)?;
        writeln!(writer)?;
        Ok(())
    }
}
