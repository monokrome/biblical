//! Parser for KJV with Strong's numbers from OSIS XML format
//!
//! Parses the CrossWire KJV2006 OSIS XML which has Strong's numbers
//! tagged on each English word/phrase.

use std::collections::HashMap;
use std::path::Path;

use quick_xml::events::Event;
use quick_xml::Reader;

use super::Result;
use crate::model::BookId;

/// A word or phrase in the tagged translation with its Strong's number(s)
#[derive(Debug, Clone)]
pub struct TaggedWord {
    /// The English text
    pub text: String,
    /// Strong's number(s) - may have multiple (e.g., "H0853 H01254")
    pub strongs: Vec<String>,
}

/// A study note (marginal note, alternate translation, etc.)
#[derive(Debug, Clone)]
pub struct StudyNote {
    /// The note content
    pub content: String,
    /// Note type (study, translation, etc.)
    pub note_type: String,
}

/// A verse with tagged words
#[derive(Debug, Clone)]
pub struct TaggedVerse {
    pub words: Vec<TaggedWord>,
    pub notes: Vec<StudyNote>,
}

impl TaggedVerse {
    /// Get the plain text of the verse (for display without Strong's)
    pub fn plain_text(&self) -> String {
        self.words
            .iter()
            .map(|w| w.text.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// Key for tagged translation lookup: (book, chapter, verse)
pub type TaggedKey = (BookId, u16, u16);

/// Index of tagged translations with per-word Strong's numbers
#[derive(Default)]
pub struct TaggedTranslationIndex {
    verses: HashMap<TaggedKey, TaggedVerse>,
}

impl TaggedTranslationIndex {
    pub fn new() -> Self {
        Self::default()
    }

    /// Load from the KJV OSIS XML file
    pub fn load(lib_dir: &Path) -> Self {
        let mut index = Self::new();

        // Look for kjvfull.xml in lib_dir
        let kjv_xml = lib_dir.join("kjv-strongs").join("kjvfull.xml");
        if kjv_xml.exists() {
            match index.parse_osis_file(&kjv_xml) {
                Ok(count) => tracing::info!("Loaded {} KJV+Strong's verses", count),
                Err(e) => tracing::warn!("Failed to load KJV+Strong's: {}", e),
            }
        }

        index
    }

    /// Parse the OSIS XML file
    fn parse_osis_file(&mut self, path: &Path) -> Result<usize> {
        let content = std::fs::read_to_string(path)?;
        let mut reader = Reader::from_str(&content);
        reader.config_mut().trim_text(true);

        let mut count = 0;
        let mut current_book: Option<BookId> = None;
        let mut current_chapter: u16 = 0;
        let mut current_verse: u16 = 0;
        let mut current_words: Vec<TaggedWord> = Vec::new();
        let mut current_notes: Vec<StudyNote> = Vec::new();
        let mut in_verse = false;
        let mut current_word_text = String::new();
        let mut current_word_strongs: Vec<String> = Vec::new();
        let mut in_word = false;
        let mut in_note = false;
        let mut current_note_text = String::new();
        let mut current_note_type = String::new();

        let mut buf = Vec::new();

        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                    match e.name().as_ref() {
                        b"div" => {
                            // Book element: <div type="book" osisID="Gen">
                            for attr in e.attributes().flatten() {
                                if attr.key.as_ref() == b"osisID" {
                                    let osis_id = String::from_utf8_lossy(&attr.value);
                                    current_book = osis_id_to_book(&osis_id);
                                }
                            }
                        }
                        b"chapter" => {
                            // Chapter: <chapter osisID="Gen.1">
                            for attr in e.attributes().flatten() {
                                if attr.key.as_ref() == b"osisID" {
                                    let osis_id = String::from_utf8_lossy(&attr.value);
                                    if let Some(ch) = parse_chapter_from_osis_id(&osis_id) {
                                        current_chapter = ch;
                                    }
                                }
                            }
                        }
                        b"verse" => {
                            // Verse start: <verse osisID="Gen.1.1" sID="Gen.1.1"/>
                            // Verse end: <verse eID="Gen.1.1"/>
                            let mut is_start = false;
                            let mut is_end = false;

                            for attr in e.attributes().flatten() {
                                match attr.key.as_ref() {
                                    b"sID" => is_start = true,
                                    b"eID" => is_end = true,
                                    b"osisID" => {
                                        let osis_id = String::from_utf8_lossy(&attr.value);
                                        if let Some(v) = parse_verse_from_osis_id(&osis_id) {
                                            current_verse = v;
                                        }
                                    }
                                    _ => {}
                                }
                            }

                            if is_start {
                                in_verse = true;
                                current_words.clear();
                                current_notes.clear();
                            } else if is_end && in_verse {
                                // Save the verse
                                if let Some(book) = current_book {
                                    if !current_words.is_empty() {
                                        let key = (book, current_chapter, current_verse);
                                        self.verses.insert(
                                            key,
                                            TaggedVerse {
                                                words: std::mem::take(&mut current_words),
                                                notes: std::mem::take(&mut current_notes),
                                            },
                                        );
                                        count += 1;
                                    }
                                }
                                in_verse = false;
                            }
                        }
                        b"w" => {
                            // Word element: <w lemma="strong:H07225">In the beginning</w>
                            in_word = true;
                            current_word_text.clear();
                            current_word_strongs.clear();

                            for attr in e.attributes().flatten() {
                                if attr.key.as_ref() == b"lemma" {
                                    let lemma = String::from_utf8_lossy(&attr.value);
                                    // Parse Strong's numbers: "strong:H07225" or "strong:H0853 strong:H01254"
                                    for part in lemma.split_whitespace() {
                                        if let Some(num) = part.strip_prefix("strong:") {
                                            current_word_strongs.push(num.to_string());
                                        }
                                    }
                                }
                            }
                        }
                        b"note" => {
                            // Note element: <note type="study">content</note>
                            in_note = true;
                            current_note_text.clear();
                            current_note_type.clear();

                            for attr in e.attributes().flatten() {
                                if attr.key.as_ref() == b"type" {
                                    current_note_type =
                                        String::from_utf8_lossy(&attr.value).to_string();
                                }
                            }
                        }
                        _ => {}
                    }
                }
                Ok(Event::Text(ref e)) => {
                    if in_note {
                        current_note_text.push_str(&e.unescape().unwrap_or_default());
                    } else if in_word {
                        current_word_text.push_str(&e.unescape().unwrap_or_default());
                    } else if in_verse {
                        // Text outside <w> tags (punctuation, etc.)
                        let text = e.unescape().unwrap_or_default().trim().to_string();
                        if !text.is_empty() {
                            // Add as untagged word (no Strong's)
                            current_words.push(TaggedWord {
                                text,
                                strongs: Vec::new(),
                            });
                        }
                    }
                }
                Ok(Event::End(ref e)) => match e.name().as_ref() {
                    b"w" if in_word => {
                        // Save the word
                        let text = current_word_text.trim().to_string();
                        if !text.is_empty() {
                            current_words.push(TaggedWord {
                                text,
                                strongs: std::mem::take(&mut current_word_strongs),
                            });
                        }
                        in_word = false;
                    }
                    b"note" if in_note => {
                        // Save the note
                        let content = current_note_text.trim().to_string();
                        if !content.is_empty() {
                            current_notes.push(StudyNote {
                                content,
                                note_type: std::mem::take(&mut current_note_type),
                            });
                        }
                        in_note = false;
                    }
                    _ => {}
                }
                Ok(Event::Eof) => break,
                Err(e) => {
                    tracing::warn!("XML parse error: {}", e);
                    break;
                }
                _ => {}
            }
            buf.clear();
        }

        Ok(count)
    }

    /// Get a tagged verse
    pub fn get(&self, book: BookId, chapter: u16, verse: u16) -> Option<&TaggedVerse> {
        let key = (book, chapter, verse);
        self.verses.get(&key)
    }

    /// Check if the index has data
    pub fn is_empty(&self) -> bool {
        self.verses.is_empty()
    }

    pub fn len(&self) -> usize {
        self.verses.len()
    }
}

/// Convert OSIS book ID to BookId
fn osis_id_to_book(osis_id: &str) -> Option<BookId> {
    match osis_id {
        "Gen" => Some(BookId::Genesis),
        "Exod" => Some(BookId::Exodus),
        "Lev" => Some(BookId::Leviticus),
        "Num" => Some(BookId::Numbers),
        "Deut" => Some(BookId::Deuteronomy),
        "Josh" => Some(BookId::Joshua),
        "Judg" => Some(BookId::Judges),
        "Ruth" => Some(BookId::Ruth),
        "1Sam" => Some(BookId::Samuel1),
        "2Sam" => Some(BookId::Samuel2),
        "1Kgs" => Some(BookId::Kings1),
        "2Kgs" => Some(BookId::Kings2),
        "1Chr" => Some(BookId::Chronicles1),
        "2Chr" => Some(BookId::Chronicles2),
        "Ezra" => Some(BookId::Ezra),
        "Neh" => Some(BookId::Nehemiah),
        "Esth" => Some(BookId::Esther),
        "Job" => Some(BookId::Job),
        "Ps" => Some(BookId::Psalms),
        "Prov" => Some(BookId::Proverbs),
        "Eccl" => Some(BookId::Ecclesiastes),
        "Song" => Some(BookId::SongOfSolomon),
        "Isa" => Some(BookId::Isaiah),
        "Jer" => Some(BookId::Jeremiah),
        "Lam" => Some(BookId::Lamentations),
        "Ezek" => Some(BookId::Ezekiel),
        "Dan" => Some(BookId::Daniel),
        "Hos" => Some(BookId::Hosea),
        "Joel" => Some(BookId::Joel),
        "Amos" => Some(BookId::Amos),
        "Obad" => Some(BookId::Obadiah),
        "Jonah" => Some(BookId::Jonah),
        "Mic" => Some(BookId::Micah),
        "Nah" => Some(BookId::Nahum),
        "Hab" => Some(BookId::Habakkuk),
        "Zeph" => Some(BookId::Zephaniah),
        "Hag" => Some(BookId::Haggai),
        "Zech" => Some(BookId::Zechariah),
        "Mal" => Some(BookId::Malachi),
        "Matt" => Some(BookId::Matthew),
        "Mark" => Some(BookId::Mark),
        "Luke" => Some(BookId::Luke),
        "John" => Some(BookId::John),
        "Acts" => Some(BookId::Acts),
        "Rom" => Some(BookId::Romans),
        "1Cor" => Some(BookId::Corinthians1),
        "2Cor" => Some(BookId::Corinthians2),
        "Gal" => Some(BookId::Galatians),
        "Eph" => Some(BookId::Ephesians),
        "Phil" => Some(BookId::Philippians),
        "Col" => Some(BookId::Colossians),
        "1Thess" => Some(BookId::Thessalonians1),
        "2Thess" => Some(BookId::Thessalonians2),
        "1Tim" => Some(BookId::Timothy1),
        "2Tim" => Some(BookId::Timothy2),
        "Titus" => Some(BookId::Titus),
        "Phlm" => Some(BookId::Philemon),
        "Heb" => Some(BookId::Hebrews),
        "Jas" => Some(BookId::James),
        "1Pet" => Some(BookId::Peter1),
        "2Pet" => Some(BookId::Peter2),
        "1John" => Some(BookId::John1),
        "2John" => Some(BookId::John2),
        "3John" => Some(BookId::John3),
        "Jude" => Some(BookId::Jude),
        "Rev" => Some(BookId::Revelation),
        _ => None,
    }
}

/// Parse chapter number from OSIS ID like "Gen.1"
fn parse_chapter_from_osis_id(osis_id: &str) -> Option<u16> {
    let parts: Vec<&str> = osis_id.split('.').collect();
    if parts.len() >= 2 {
        parts[1].parse().ok()
    } else {
        None
    }
}

/// Parse verse number from OSIS ID like "Gen.1.1"
fn parse_verse_from_osis_id(osis_id: &str) -> Option<u16> {
    let parts: Vec<&str> = osis_id.split('.').collect();
    if parts.len() >= 3 {
        parts[2].parse().ok()
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_osis_id_to_book() {
        assert_eq!(osis_id_to_book("Gen"), Some(BookId::Genesis));
        assert_eq!(osis_id_to_book("Rev"), Some(BookId::Revelation));
        assert_eq!(osis_id_to_book("Unknown"), None);
    }

    #[test]
    fn test_parse_chapter() {
        assert_eq!(parse_chapter_from_osis_id("Gen.1"), Some(1));
        assert_eq!(parse_chapter_from_osis_id("Ps.119"), Some(119));
    }

    #[test]
    fn test_parse_verse() {
        assert_eq!(parse_verse_from_osis_id("Gen.1.1"), Some(1));
        assert_eq!(parse_verse_from_osis_id("Ps.119.176"), Some(176));
    }

    #[test]
    fn test_tagged_verse_plain_text() {
        let verse = TaggedVerse {
            words: vec![
                TaggedWord {
                    text: "In the beginning".to_string(),
                    strongs: vec!["H07225".to_string()],
                },
                TaggedWord {
                    text: "God".to_string(),
                    strongs: vec!["H0430".to_string()],
                },
                TaggedWord {
                    text: "created".to_string(),
                    strongs: vec!["H0853".to_string(), "H01254".to_string()],
                },
            ],
            notes: vec![],
        };

        assert_eq!(verse.plain_text(), "In the beginning God created");
    }

    #[test]
    #[ignore] // Run with: cargo test test_load_real_file -- --ignored
    fn test_load_real_file() {
        let lib_dir = std::path::Path::new("./lib");
        let index = TaggedTranslationIndex::load(lib_dir);

        // Should have loaded verses
        assert!(!index.is_empty(), "Index should not be empty");
        println!("Loaded {} verses", index.len());

        // Check Genesis 1:1
        let verse = index.get(BookId::Genesis, 1, 1);
        assert!(verse.is_some(), "Should have Genesis 1:1");

        let verse = verse.unwrap();
        println!("Genesis 1:1: {}", verse.plain_text());
        println!("Words: {:?}", verse.words);

        // Verify first word
        assert!(!verse.words.is_empty());
        assert!(verse.words[0].text.contains("beginning"));
        assert!(!verse.words[0].strongs.is_empty());

        // Check Matthew 1:1 (NT with Greek Strong's)
        let matt = index.get(BookId::Matthew, 1, 1);
        assert!(matt.is_some(), "Should have Matthew 1:1");

        let matt = matt.unwrap();
        println!("Matthew 1:1: {}", matt.plain_text());
        println!("Words: {:?}", matt.words);

        // Verify Greek Strong's numbers (G*)
        assert!(!matt.words.is_empty());
        let has_greek_strongs = matt
            .words
            .iter()
            .any(|w| w.strongs.iter().any(|s| s.starts_with('G')));
        assert!(has_greek_strongs, "Matthew should have Greek Strong's numbers");

        // Check Genesis 1:4 which has a study note
        let gen1_4 = index.get(BookId::Genesis, 1, 4);
        assert!(gen1_4.is_some(), "Should have Genesis 1:4");
        let gen1_4 = gen1_4.unwrap();
        println!("Genesis 1:4 notes: {:?}", gen1_4.notes);
        assert!(!gen1_4.notes.is_empty(), "Genesis 1:4 should have study notes");
    }
}
