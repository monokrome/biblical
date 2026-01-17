use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::model::BookId;

/// What a note is attached to
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum NoteKind {
    /// Note on a specific verse (book, chapter, verse)
    Verse(BookId, u16, u16),
    /// Note on a word by Strong's number (e.g., "H1121")
    Strongs(String),
    /// Note on a concept/theme (e.g., "polarity")
    Concept(String),
}

/// A single note
#[derive(Debug, Clone)]
pub struct Note {
    pub kind: NoteKind,
    pub title: String,
    pub content: String,
    pub tags: Vec<String>,
    pub file_path: PathBuf,
}

/// Index of all loaded notes
#[derive(Debug, Default)]
pub struct NoteIndex {
    /// Notes by verse reference
    verses: HashMap<(BookId, u16, u16), Vec<Note>>,
    /// Notes by Strong's number
    strongs: HashMap<String, Vec<Note>>,
    /// Notes by concept
    concepts: HashMap<String, Vec<Note>>,
}

impl NoteIndex {
    pub fn new() -> Self {
        Self::default()
    }

    /// Load all notes from a directory
    pub fn load(notes_dir: &Path) -> std::io::Result<Self> {
        let mut index = Self::new();

        // Load verse notes
        let verses_dir = notes_dir.join("verses");
        if verses_dir.exists() {
            index.load_verse_notes(&verses_dir)?;
        }

        // Load Strong's notes
        let strongs_dir = notes_dir.join("words");
        if strongs_dir.exists() {
            index.load_strongs_notes(&strongs_dir)?;
        }

        // Load concept notes
        let concepts_dir = notes_dir.join("concepts");
        if concepts_dir.exists() {
            index.load_concept_notes(&concepts_dir)?;
        }

        Ok(index)
    }

    fn load_verse_notes(&mut self, dir: &Path) -> std::io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.extension().map_or(false, |e| e == "md") {
                if let Some(note) = parse_verse_note(&path) {
                    if let NoteKind::Verse(book, ch, vs) = &note.kind {
                        self.verses.entry((*book, *ch, *vs)).or_default().push(note);
                    }
                }
            }
        }
        Ok(())
    }

    fn load_strongs_notes(&mut self, dir: &Path) -> std::io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.extension().map_or(false, |e| e == "md") {
                if let Some(note) = parse_strongs_note(&path) {
                    if let NoteKind::Strongs(ref num) = note.kind {
                        self.strongs.entry(num.clone()).or_default().push(note);
                    }
                }
            }
        }
        Ok(())
    }

    fn load_concept_notes(&mut self, dir: &Path) -> std::io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.extension().map_or(false, |e| e == "md") {
                if let Some(note) = parse_concept_note(&path) {
                    if let NoteKind::Concept(ref name) = note.kind {
                        self.concepts.entry(name.clone()).or_default().push(note);
                    }
                }
            }
        }
        Ok(())
    }

    /// Get notes for a specific verse
    pub fn get_verse_notes(&self, book: BookId, chapter: u16, verse: u16) -> Option<&Vec<Note>> {
        self.verses.get(&(book, chapter, verse))
    }

    /// Get notes for a Strong's number
    pub fn get_strongs_notes(&self, strongs: &str) -> Option<&Vec<Note>> {
        self.strongs.get(strongs)
    }

    /// Get notes for a concept
    pub fn get_concept_notes(&self, concept: &str) -> Option<&Vec<Note>> {
        self.concepts.get(concept)
    }

    /// Check if a verse has any notes
    pub fn has_verse_notes(&self, book: BookId, chapter: u16, verse: u16) -> bool {
        self.verses.contains_key(&(book, chapter, verse))
    }

    /// Check if a Strong's number has any notes
    pub fn has_strongs_notes(&self, strongs: &str) -> bool {
        self.strongs.contains_key(strongs)
    }

    /// Get all concept names
    pub fn concept_names(&self) -> Vec<&String> {
        self.concepts.keys().collect()
    }

    /// Total number of notes
    pub fn len(&self) -> usize {
        self.verses.values().map(|v| v.len()).sum::<usize>()
            + self.strongs.values().map(|v| v.len()).sum::<usize>()
            + self.concepts.values().map(|v| v.len()).sum::<usize>()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Parse a verse note from a markdown file
/// Filename format: gen-1-1.md, lev-18-22.md, etc.
fn parse_verse_note(path: &Path) -> Option<Note> {
    let filename = path.file_stem()?.to_str()?;
    let parts: Vec<&str> = filename.split('-').collect();

    if parts.len() < 3 {
        return None;
    }

    let book = parse_book_abbrev(parts[0])?;
    let chapter: u16 = parts[1].parse().ok()?;
    let verse: u16 = parts[2].parse().ok()?;

    let content = fs::read_to_string(path).ok()?;
    let (title, body, tags) = parse_note_content(&content);

    Some(Note {
        kind: NoteKind::Verse(book, chapter, verse),
        title,
        content: body,
        tags,
        file_path: path.to_path_buf(),
    })
}

/// Parse a Strong's note from a markdown file
/// Filename format: H1121.md, G3056.md, etc.
fn parse_strongs_note(path: &Path) -> Option<Note> {
    let filename = path.file_stem()?.to_str()?;

    // Validate it looks like a Strong's number
    if !filename.starts_with('H') && !filename.starts_with('G') {
        return None;
    }

    let content = fs::read_to_string(path).ok()?;
    let (title, body, tags) = parse_note_content(&content);

    Some(Note {
        kind: NoteKind::Strongs(filename.to_uppercase()),
        title,
        content: body,
        tags,
        file_path: path.to_path_buf(),
    })
}

/// Parse a concept note from a markdown file
fn parse_concept_note(path: &Path) -> Option<Note> {
    let filename = path.file_stem()?.to_str()?;
    let content = fs::read_to_string(path).ok()?;
    let (title, body, tags) = parse_note_content(&content);

    Some(Note {
        kind: NoteKind::Concept(filename.to_string()),
        title,
        content: body,
        tags,
        file_path: path.to_path_buf(),
    })
}

/// Parse note content - extract title from first # heading, tags from #hashtags
fn parse_note_content(content: &str) -> (String, String, Vec<String>) {
    let mut title = String::new();
    let mut body_lines = Vec::new();
    let mut tags = Vec::new();

    for line in content.lines() {
        if title.is_empty() && line.starts_with("# ") {
            title = line.trim_start_matches("# ").to_string();
        } else {
            body_lines.push(line);

            // Extract hashtags
            for word in line.split_whitespace() {
                if word.starts_with('#') && word.len() > 1 {
                    let tag = word
                        .trim_start_matches('#')
                        .trim_end_matches(|c: char| !c.is_alphanumeric());
                    if !tag.is_empty() {
                        tags.push(tag.to_string());
                    }
                }
            }
        }
    }

    (title, body_lines.join("\n").trim().to_string(), tags)
}

fn parse_book_abbrev(abbrev: &str) -> Option<BookId> {
    match abbrev.to_lowercase().as_str() {
        "gen" | "genesis" => Some(BookId::Genesis),
        "exo" | "exod" | "exodus" => Some(BookId::Exodus),
        "lev" | "leviticus" => Some(BookId::Leviticus),
        "num" | "numbers" => Some(BookId::Numbers),
        "deu" | "deut" | "deuteronomy" => Some(BookId::Deuteronomy),
        "jos" | "josh" | "joshua" => Some(BookId::Joshua),
        "jdg" | "judg" | "judges" => Some(BookId::Judges),
        "rut" | "ruth" => Some(BookId::Ruth),
        "1sa" | "1sam" => Some(BookId::Samuel1),
        "2sa" | "2sam" => Some(BookId::Samuel2),
        "1ki" | "1kgs" => Some(BookId::Kings1),
        "2ki" | "2kgs" => Some(BookId::Kings2),
        "1ch" | "1chr" => Some(BookId::Chronicles1),
        "2ch" | "2chr" => Some(BookId::Chronicles2),
        "ezr" | "ezra" => Some(BookId::Ezra),
        "neh" | "nehemiah" => Some(BookId::Nehemiah),
        "est" | "esth" | "esther" => Some(BookId::Esther),
        "job" => Some(BookId::Job),
        "psa" | "ps" | "psalms" => Some(BookId::Psalms),
        "pro" | "prov" | "proverbs" => Some(BookId::Proverbs),
        "ecc" | "eccl" | "ecclesiastes" => Some(BookId::Ecclesiastes),
        "sng" | "song" => Some(BookId::SongOfSolomon),
        "isa" | "isaiah" => Some(BookId::Isaiah),
        "jer" | "jeremiah" => Some(BookId::Jeremiah),
        "lam" | "lamentations" => Some(BookId::Lamentations),
        "eze" | "ezek" | "ezekiel" => Some(BookId::Ezekiel),
        "dan" | "daniel" => Some(BookId::Daniel),
        "hos" | "hosea" => Some(BookId::Hosea),
        "joe" | "joel" => Some(BookId::Joel),
        "amo" | "amos" => Some(BookId::Amos),
        "oba" | "obad" | "obadiah" => Some(BookId::Obadiah),
        "jon" | "jonah" => Some(BookId::Jonah),
        "mic" | "micah" => Some(BookId::Micah),
        "nah" | "nahum" => Some(BookId::Nahum),
        "hab" | "habakkuk" => Some(BookId::Habakkuk),
        "zep" | "zeph" | "zephaniah" => Some(BookId::Zephaniah),
        "hag" | "haggai" => Some(BookId::Haggai),
        "zec" | "zech" | "zechariah" => Some(BookId::Zechariah),
        "mal" | "malachi" => Some(BookId::Malachi),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_note_content() {
        let content = "# My Title\n\nSome content here.\n\nMore with #tag1 and #tag2.";
        let (title, body, tags) = parse_note_content(content);

        assert_eq!(title, "My Title");
        assert!(body.contains("Some content"));
        assert!(tags.contains(&"tag1".to_string()));
        assert!(tags.contains(&"tag2".to_string()));
    }

    #[test]
    fn test_parse_book_abbrev() {
        assert_eq!(parse_book_abbrev("gen"), Some(BookId::Genesis));
        assert_eq!(parse_book_abbrev("lev"), Some(BookId::Leviticus));
        assert_eq!(parse_book_abbrev("1sam"), Some(BookId::Samuel1));
    }
}
