//! Byzantine Majority Text parser.
//!
//! Parses the Robinson-Pierpont Byzantine Greek NT from CSV format.

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use crate::model::{
    Book, BookId, Case, Chapter, Gender, GramNumber, Mood, Morphology, PartOfSpeech, Person,
    Reference, Tense, Verse, Voice, Word,
};

use super::{ParseError, Parser, Result};

/// Maps Byzantine file names to BookId
fn file_to_book_id(filename: &str) -> Option<BookId> {
    let name = filename.trim_end_matches(".csv");
    match name {
        "MAT" => Some(BookId::Matthew),
        "MAR" => Some(BookId::Mark),
        "LUK" => Some(BookId::Luke),
        "JOH" => Some(BookId::John),
        "ACT" | "ACT24" => Some(BookId::Acts),
        "ROM" => Some(BookId::Romans),
        "1CO" => Some(BookId::Corinthians1),
        "2CO" => Some(BookId::Corinthians2),
        "GAL" => Some(BookId::Galatians),
        "EPH" => Some(BookId::Ephesians),
        "PHP" => Some(BookId::Philippians),
        "COL" => Some(BookId::Colossians),
        "1TH" => Some(BookId::Thessalonians1),
        "2TH" => Some(BookId::Thessalonians2),
        "1TI" => Some(BookId::Timothy1),
        "2TI" => Some(BookId::Timothy2),
        "TIT" => Some(BookId::Titus),
        "PHM" => Some(BookId::Philemon),
        "HEB" => Some(BookId::Hebrews),
        "JAM" => Some(BookId::James),
        "1PE" => Some(BookId::Peter1),
        "2PE" => Some(BookId::Peter2),
        "1JO" => Some(BookId::John1),
        "2JO" => Some(BookId::John2),
        "3JO" => Some(BookId::John3),
        "JUD" => Some(BookId::Jude),
        "REV" => Some(BookId::Revelation),
        "PA" => None, // Pericope Adulterae (John 7:53-8:11) - skip standalone
        _ => None,
    }
}

fn book_title(id: BookId) -> &'static str {
    match id {
        BookId::Matthew => "Matthew",
        BookId::Mark => "Mark",
        BookId::Luke => "Luke",
        BookId::John => "John",
        BookId::Acts => "Acts",
        BookId::Romans => "Romans",
        BookId::Corinthians1 => "1 Corinthians",
        BookId::Corinthians2 => "2 Corinthians",
        BookId::Galatians => "Galatians",
        BookId::Ephesians => "Ephesians",
        BookId::Philippians => "Philippians",
        BookId::Colossians => "Colossians",
        BookId::Thessalonians1 => "1 Thessalonians",
        BookId::Thessalonians2 => "2 Thessalonians",
        BookId::Timothy1 => "1 Timothy",
        BookId::Timothy2 => "2 Timothy",
        BookId::Titus => "Titus",
        BookId::Philemon => "Philemon",
        BookId::Hebrews => "Hebrews",
        BookId::James => "James",
        BookId::Peter1 => "1 Peter",
        BookId::Peter2 => "2 Peter",
        BookId::John1 => "1 John",
        BookId::John2 => "2 John",
        BookId::John3 => "3 John",
        BookId::Jude => "Jude",
        BookId::Revelation => "Revelation",
        _ => "Unknown",
    }
}

pub struct ByzantineParser {
    /// If true, use strongs/with-parsing format; otherwise use ccat/no-variants
    with_strongs: bool,
}

impl ByzantineParser {
    pub fn new() -> Self {
        Self { with_strongs: true }
    }

    pub fn without_strongs() -> Self {
        Self { with_strongs: false }
    }

    fn base_path<'a>(&self, lib_dir: &'a Path) -> std::path::PathBuf {
        if self.with_strongs {
            lib_dir.join("byzantine/csv-unicode/strongs/with-parsing")
        } else {
            lib_dir.join("byzantine/csv-unicode/ccat/no-variants")
        }
    }

    fn parse_strongs_text(&self, text: &str) -> Vec<Word> {
        // Format: "word strongs {morph} word strongs {morph} ..."
        let mut words = Vec::new();
        let mut chars = text.chars().peekable();

        while chars.peek().is_some() {
            // Skip whitespace
            while chars.peek().map(|c| c.is_whitespace()).unwrap_or(false) {
                chars.next();
            }

            if chars.peek().is_none() {
                break;
            }

            // Read word (until space or digit)
            let mut word_text = String::new();
            while let Some(&c) = chars.peek() {
                if c.is_whitespace() || c.is_ascii_digit() {
                    break;
                }
                word_text.push(chars.next().unwrap());
            }

            // Skip whitespace
            while chars.peek().map(|c| c.is_whitespace()).unwrap_or(false) {
                chars.next();
            }

            // Read strongs number
            let mut strongs = String::new();
            while let Some(&c) = chars.peek() {
                if !c.is_ascii_digit() {
                    break;
                }
                strongs.push(chars.next().unwrap());
            }

            // Skip whitespace
            while chars.peek().map(|c| c.is_whitespace()).unwrap_or(false) {
                chars.next();
            }

            // Read morphology {CODE}
            let mut morph = String::new();
            if chars.peek() == Some(&'{') {
                chars.next(); // skip '{'
                while let Some(&c) = chars.peek() {
                    if c == '}' {
                        chars.next();
                        break;
                    }
                    morph.push(chars.next().unwrap());
                }
            }

            if !word_text.is_empty() {
                let strongs_code = if strongs.is_empty() {
                    None
                } else {
                    Some(format!("G{}", strongs))
                };

                let parsed_morph = if morph.is_empty() {
                    None
                } else {
                    parse_greek_morphology(&morph)
                };

                words.push(Word {
                    text: word_text,
                    lemma: None,
                    strongs: strongs_code,
                    morph: parsed_morph,
                    variants: Vec::new(),
                    gloss: None,
                    transliteration: None,
                });
            }
        }

        words
    }

    fn parse_plain_text(&self, text: &str) -> Vec<Word> {
        // Simple: split on whitespace, each word is a Word
        // Remove paragraph markers (¶)
        text.split_whitespace()
            .filter(|w| *w != "¶")
            .map(|w| {
                let clean = w.trim_matches(|c: char| c.is_ascii_punctuation());
                Word {
                    text: clean.to_string(),
                    lemma: None,
                    strongs: None,
                    morph: None,
                    variants: Vec::new(),
                    gloss: None,
                    transliteration: None,
                }
            })
            .filter(|w| !w.text.is_empty())
            .collect()
    }
}

impl Default for ByzantineParser {
    fn default() -> Self {
        Self::new()
    }
}

impl Parser for ByzantineParser {
    fn parse_file(&self, path: &Path) -> Result<Book> {
        let filename = path
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| ParseError::InvalidFormat("Invalid filename".to_string()))?;

        let book_id = file_to_book_id(filename)
            .ok_or_else(|| ParseError::InvalidFormat(format!("Unknown book: {}", filename)))?;

        let file = File::open(path)?;
        let reader = BufReader::new(file);
        let mut lines = reader.lines();

        // Skip header
        lines.next();

        let mut chapters: HashMap<u16, Vec<Verse>> = HashMap::new();

        for line in lines {
            let line = line?;
            let parts: Vec<&str> = line.splitn(3, ',').collect();
            if parts.len() < 3 {
                continue;
            }

            let chapter: u16 = parts[0].parse().map_err(|_| {
                ParseError::InvalidFormat(format!("Invalid chapter: {}", parts[0]))
            })?;
            let verse_num: u16 = parts[1].parse().map_err(|_| {
                ParseError::InvalidFormat(format!("Invalid verse: {}", parts[1]))
            })?;

            // Remove surrounding quotes if present
            let text = parts[2].trim_matches('"');

            let words = if self.with_strongs {
                self.parse_strongs_text(text)
            } else {
                self.parse_plain_text(text)
            };

            let verse = Verse::new(Reference::new(book_id, chapter, verse_num), words);

            chapters.entry(chapter).or_default().push(verse);
        }

        // Convert to sorted chapters
        let mut chapter_nums: Vec<_> = chapters.keys().copied().collect();
        chapter_nums.sort();

        let chapters: Vec<Chapter> = chapter_nums
            .into_iter()
            .map(|num| {
                let mut verses = chapters.remove(&num).unwrap();
                verses.sort_by_key(|v| v.reference.verse);
                Chapter { number: num, verses }
            })
            .collect();

        Ok(Book {
            id: book_id,
            title: book_title(book_id).to_string(),
            chapters,
            source: Some("Byzantine Majority Text".to_string()),
        })
    }

    fn parse_directory(&self, path: &Path) -> Result<Vec<Book>> {
        let base = self.base_path(path);
        if !base.exists() {
            return Ok(Vec::new());
        }

        let mut books = Vec::new();

        for entry in std::fs::read_dir(&base)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().map(|e| e == "csv").unwrap_or(false) {
                match self.parse_file(&path) {
                    Ok(book) => books.push(book),
                    Err(e) => {
                        tracing::warn!("Failed to parse {:?}: {}", path, e);
                    }
                }
            }
        }

        // Sort by canonical order
        books.sort_by_key(|b| nt_book_order(b.id));

        Ok(books)
    }
}

fn nt_book_order(id: BookId) -> u8 {
    match id {
        BookId::Matthew => 1,
        BookId::Mark => 2,
        BookId::Luke => 3,
        BookId::John => 4,
        BookId::Acts => 5,
        BookId::Romans => 6,
        BookId::Corinthians1 => 7,
        BookId::Corinthians2 => 8,
        BookId::Galatians => 9,
        BookId::Ephesians => 10,
        BookId::Philippians => 11,
        BookId::Colossians => 12,
        BookId::Thessalonians1 => 13,
        BookId::Thessalonians2 => 14,
        BookId::Timothy1 => 15,
        BookId::Timothy2 => 16,
        BookId::Titus => 17,
        BookId::Philemon => 18,
        BookId::Hebrews => 19,
        BookId::James => 20,
        BookId::Peter1 => 21,
        BookId::Peter2 => 22,
        BookId::John1 => 23,
        BookId::John2 => 24,
        BookId::John3 => 25,
        BookId::Jude => 26,
        BookId::Revelation => 27,
        _ => 255,
    }
}

/// Parse Greek morphology codes like "N-NSF" (Noun, Nominative Singular Feminine)
fn parse_greek_morphology(code: &str) -> Option<Morphology> {
    // Format: POS-CASE_NUMBER_GENDER or variations
    // Examples: N-NSF, V-AAI-3S, T-ASM, CONJ, PREP, ADV
    let parts: Vec<&str> = code.split('-').collect();

    let pos = parts.first().and_then(|&s| greek_pos_to_enum(s))?;

    let (person, gender, number, case, tense, voice, mood) = if parts.len() > 1 {
        parse_greek_inflection(parts.get(1).copied(), parts.get(2).copied())
    } else {
        (None, None, None, None, None, None, None)
    };

    Some(Morphology {
        part_of_speech: pos,
        person,
        number,
        gender,
        tense,
        voice,
        mood,
        case,
        hebrew_stem: None,
    })
}

fn greek_pos_to_enum(code: &str) -> Option<PartOfSpeech> {
    match code {
        "N" => Some(PartOfSpeech::Noun),
        "V" => Some(PartOfSpeech::Verb),
        "A" => Some(PartOfSpeech::Adjective),
        "T" => Some(PartOfSpeech::Article),
        "P" | "R" | "D" => Some(PartOfSpeech::Pronoun),
        "CONJ" | "C" => Some(PartOfSpeech::Conjunction),
        "PREP" => Some(PartOfSpeech::Preposition),
        "ADV" => Some(PartOfSpeech::Adverb),
        "PRT" | "PRT-N" | "X" => Some(PartOfSpeech::Particle),
        "INJ" | "I" => Some(PartOfSpeech::Interjection),
        _ => None,
    }
}

fn parse_greek_inflection(
    code1: Option<&str>,
    code2: Option<&str>,
) -> (
    Option<Person>,
    Option<Gender>,
    Option<GramNumber>,
    Option<Case>,
    Option<Tense>,
    Option<Voice>,
    Option<Mood>,
) {
    let mut gender = None;
    let mut number = None;
    let mut person = None;
    let mut case = None;
    let mut tense = None;
    let mut voice = None;
    let mut mood = None;

    // Parse both code segments
    for code in [code1, code2].into_iter().flatten() {
        let chars: Vec<char> = code.chars().collect();

        for (i, &c) in chars.iter().enumerate() {
            match c {
                // Tense (in verb codes at position 0)
                'P' if i == 0 => tense = Some(Tense::Present),
                'I' if i == 0 => tense = Some(Tense::Imperfect),
                'F' if i == 0 => tense = Some(Tense::Future),
                'R' if i == 0 => tense = Some(Tense::Perfect),
                'L' if i == 0 => tense = Some(Tense::Pluperfect),
                'A' if i == 0 && code.len() >= 2 => {
                    // A at start could be Accusative case or Aorist tense
                    if chars.get(1) == Some(&'A') || chars.get(1) == Some(&'P') || chars.get(1) == Some(&'M') {
                        // Tense-voice pattern like AAI, API, AMI
                        tense = Some(Tense::Aorist);
                    } else {
                        case = Some(Case::Accusative);
                    }
                }
                // Case (at start of code)
                'N' if i == 0 && gender.is_none() => case = Some(Case::Nominative),
                'G' if i == 0 => case = Some(Case::Genitive),
                'D' if i == 0 => case = Some(Case::Dative),
                'V' if i == 0 => case = Some(Case::Vocative),
                // Voice (at position 1)
                'A' if i == 1 => voice = Some(Voice::Active),
                'M' if i == 1 => voice = Some(Voice::Middle),
                'P' if i == 1 => voice = Some(Voice::Passive),
                // Mood (at position 2)
                'I' if i == 2 => mood = Some(Mood::Indicative),
                'S' if i == 2 => mood = Some(Mood::Subjunctive),
                'O' if i == 2 => mood = Some(Mood::Optative),
                'M' if i == 2 => mood = Some(Mood::Imperative),
                'N' if i == 2 => mood = Some(Mood::Infinitive),
                // Gender (unconditional, checked last)
                'M' => gender = Some(Gender::Masculine),
                'F' => gender = Some(Gender::Feminine),
                'N' if i > 0 || gender.is_some() => gender = Some(Gender::Neuter),
                // Number
                'S' => number = Some(GramNumber::Singular),
                'P' => number = Some(GramNumber::Plural),
                // Person
                '1' => person = Some(Person::First),
                '2' => person = Some(Person::Second),
                '3' => person = Some(Person::Third),
                _ => {}
            }
        }
    }

    (person, gender, number, case, tense, voice, mood)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_strongs_text() {
        let parser = ByzantineParser::new();
        let text = "βιβλος 976 {N-NSF} γενεσεως 1078 {N-GSF}";
        let words = parser.parse_strongs_text(text);

        assert_eq!(words.len(), 2);
        assert_eq!(words[0].text, "βιβλος");
        assert_eq!(words[0].strongs, Some("G976".to_string()));
        assert_eq!(words[1].text, "γενεσεως");
        assert_eq!(words[1].strongs, Some("G1078".to_string()));
    }

    #[test]
    fn test_file_to_book_id() {
        assert_eq!(file_to_book_id("MAT.csv"), Some(BookId::Matthew));
        assert_eq!(file_to_book_id("REV.csv"), Some(BookId::Revelation));
        assert_eq!(file_to_book_id("1CO.csv"), Some(BookId::Corinthians1));
    }
}
