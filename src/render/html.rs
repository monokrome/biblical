use std::io::Write;

use super::{Renderer, Result};
use crate::model::{Book, Chapter, Verse};

pub struct HtmlRenderer {
    include_css: bool,
    include_morphology: bool,
}

impl HtmlRenderer {
    pub fn new() -> Self {
        Self {
            include_css: true,
            include_morphology: true,
        }
    }

    pub fn minimal() -> Self {
        Self {
            include_css: false,
            include_morphology: false,
        }
    }

    fn write_css<W: Write>(&self, writer: &mut W) -> Result<()> {
        writeln!(
            writer,
            r#"<style>
.book {{ font-family: 'SBL Hebrew', 'SBL Greek', serif; }}
.chapter {{ margin-bottom: 2em; }}
.verse {{ margin-bottom: 0.5em; }}
.verse-num {{ font-weight: bold; color: #666; margin-right: 0.5em; }}
.word {{ cursor: help; }}
.word:hover {{ background-color: #ffffcc; }}
.strongs {{ font-size: 0.8em; color: #999; }}
.lemma {{ font-style: italic; }}
</style>"#
        )?;
        Ok(())
    }
}

impl Default for HtmlRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl Renderer for HtmlRenderer {
    fn render_book<W: Write>(&self, book: &Book, writer: &mut W) -> Result<()> {
        writeln!(writer, "<!DOCTYPE html>")?;
        writeln!(writer, "<html lang=\"en\">")?;
        writeln!(writer, "<head>")?;
        writeln!(writer, "<meta charset=\"UTF-8\">")?;
        writeln!(writer, "<title>{}</title>", book.title)?;
        if self.include_css {
            self.write_css(writer)?;
        }
        writeln!(writer, "</head>")?;
        writeln!(writer, "<body>")?;
        writeln!(writer, "<div class=\"book\">")?;
        writeln!(writer, "<h1>{}</h1>", book.title)?;

        for chapter in &book.chapters {
            self.render_chapter(chapter, writer)?;
        }

        writeln!(writer, "</div>")?;
        writeln!(writer, "</body>")?;
        writeln!(writer, "</html>")?;
        Ok(())
    }

    fn render_chapter<W: Write>(&self, chapter: &Chapter, writer: &mut W) -> Result<()> {
        writeln!(writer, "<div class=\"chapter\">")?;
        writeln!(writer, "<h2>Chapter {}</h2>", chapter.number)?;

        for verse in &chapter.verses {
            self.render_verse(verse, writer)?;
        }

        writeln!(writer, "</div>")?;
        Ok(())
    }

    fn render_verse<W: Write>(&self, verse: &Verse, writer: &mut W) -> Result<()> {
        writeln!(writer, "<p class=\"verse\">")?;
        write!(
            writer,
            "<span class=\"verse-num\">{}</span>",
            verse.reference.verse
        )?;

        for word in &verse.words {
            if self.include_morphology {
                let title = word
                    .strongs
                    .as_ref()
                    .map(|s| format!("Strong's: {}", s))
                    .unwrap_or_default();

                write!(writer, "<span class=\"word\" title=\"{}\">", title)?;
                write!(writer, "{}", word.text)?;
                if let Some(ref strongs) = word.strongs {
                    write!(writer, "<sub class=\"strongs\">{}</sub>", strongs)?;
                }
                write!(writer, "</span> ")?;
            } else {
                write!(writer, "{} ", word.text)?;
            }
        }

        writeln!(writer, "</p>")?;
        Ok(())
    }
}
