use serde::{Deserialize, Serialize};

use super::apparatus::Variant;
use super::morphology::Morphology;
use super::reference::Reference;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Word {
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lemma: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strongs: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub morph: Option<Morphology>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub variants: Vec<Variant>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gloss: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transliteration: Option<String>,
}

impl Word {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            lemma: None,
            strongs: None,
            morph: None,
            variants: Vec::new(),
            gloss: None,
            transliteration: None,
        }
    }

    pub fn with_lemma(mut self, lemma: impl Into<String>) -> Self {
        self.lemma = Some(lemma.into());
        self
    }

    pub fn with_strongs(mut self, strongs: impl Into<String>) -> Self {
        self.strongs = Some(strongs.into());
        self
    }

    pub fn with_morph(mut self, morph: Morphology) -> Self {
        self.morph = Some(morph);
        self
    }

    pub fn with_gloss(mut self, gloss: impl Into<String>) -> Self {
        self.gloss = Some(gloss.into());
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note_type: Option<NoteType>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NoteType {
    Textual,
    Translation,
    Explanation,
    CrossReference,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Verse {
    pub reference: Reference,
    pub words: Vec<Word>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<Note>,
}

impl Verse {
    pub fn new(reference: Reference, words: Vec<Word>) -> Self {
        Self {
            reference,
            words,
            notes: Vec::new(),
        }
    }

    pub fn plain_text(&self) -> String {
        self.words
            .iter()
            .map(|w| w.text.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chapter {
    pub number: u16,
    pub verses: Vec<Verse>,
}

impl Chapter {
    pub fn new(number: u16) -> Self {
        Self {
            number,
            verses: Vec::new(),
        }
    }

    pub fn verse_count(&self) -> usize {
        self.verses.len()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Book {
    pub id: super::reference::BookId,
    pub title: String,
    pub chapters: Vec<Chapter>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

impl Book {
    pub fn new(id: super::reference::BookId, title: impl Into<String>) -> Self {
        Self {
            id,
            title: title.into(),
            chapters: Vec::new(),
            source: None,
        }
    }

    pub fn chapter_count(&self) -> usize {
        self.chapters.len()
    }

    pub fn verse_count(&self) -> usize {
        self.chapters.iter().map(|c| c.verse_count()).sum()
    }

    pub fn word_count(&self) -> usize {
        self.chapters
            .iter()
            .flat_map(|c| &c.verses)
            .map(|v| v.words.len())
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::BookId;

    #[test]
    fn test_word_builder() {
        let word = Word::new("λόγος")
            .with_lemma("λόγος")
            .with_strongs("G3056")
            .with_gloss("word");

        assert_eq!(word.text, "λόγος");
        assert_eq!(word.lemma, Some("λόγος".to_string()));
        assert_eq!(word.strongs, Some("G3056".to_string()));
    }

    #[test]
    fn test_verse_plain_text() {
        let verse = Verse::new(
            Reference::new(BookId::John, 1, 1),
            vec![
                Word::new("Ἐν"),
                Word::new("ἀρχῇ"),
                Word::new("ἦν"),
                Word::new("ὁ"),
                Word::new("λόγος"),
            ],
        );
        assert_eq!(verse.plain_text(), "Ἐν ἀρχῇ ἦν ὁ λόγος");
    }
}
