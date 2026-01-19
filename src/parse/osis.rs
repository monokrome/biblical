use std::path::Path;

use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;

use super::xml_utils::{get_attr, parse_chapter_from_osis_id, parse_verse_from_osis_id};
use super::{ParseError, Parser, Result};
use crate::model::{
    Book, BookId, Chapter, Gender, GramNumber, HebrewStem, Morphology, PartOfSpeech, Person,
    Reference, Verse, Word,
};

pub struct OsisParser;

impl OsisParser {
    pub fn new() -> Self {
        Self
    }
}

impl Default for OsisParser {
    fn default() -> Self {
        Self::new()
    }
}

impl Parser for OsisParser {
    fn parse_file(&self, path: &Path) -> Result<Book> {
        parse_osis_file(path)
    }

    fn parse_directory(&self, path: &Path) -> Result<Vec<Book>> {
        let mut books = Vec::new();

        for entry in std::fs::read_dir(path)? {
            let entry = entry?;
            let file_path = entry.path();

            if file_path.extension().map_or(false, |e| e == "xml") {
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

/// Parser state for OSIS XML processing
struct OsisParseState {
    current_book: Option<BookId>,
    current_chapter: u16,
    current_verse: u16,
    words: Vec<Word>,
    verses: Vec<Verse>,
    chapters: Vec<Chapter>,
    in_word: bool,
    current_word_text: String,
    current_lemma: Option<String>,
    current_morph: Option<String>,
}

impl OsisParseState {
    fn new() -> Self {
        Self {
            current_book: None,
            current_chapter: 0,
            current_verse: 0,
            words: Vec::new(),
            verses: Vec::new(),
            chapters: Vec::new(),
            in_word: false,
            current_word_text: String::new(),
            current_lemma: None,
            current_morph: None,
        }
    }

    fn handle_div_start(&mut self, e: &BytesStart) {
        if let Some(id) = get_attr(e, b"osisID") {
            self.current_book = parse_osis_book_id(&id);
        }
    }

    fn handle_chapter_start(&mut self, e: &BytesStart) {
        if let Some(id) = get_attr(e, b"osisID") {
            if let Some(ch) = parse_chapter_from_osis_id(&id) {
                self.finalize_chapter();
                self.current_chapter = ch;
            }
        }
    }

    fn handle_verse_start(&mut self, e: &BytesStart) {
        if let Some(id) = get_attr(e, b"osisID") {
            if let Some(v) = parse_verse_from_osis_id(&id) {
                self.current_verse = v;
            }
        }
    }

    fn handle_word_start(&mut self, e: &BytesStart) {
        self.in_word = true;
        self.current_word_text.clear();
        self.current_lemma = get_attr(e, b"lemma");
        self.current_morph = get_attr(e, b"morph");
    }

    fn handle_word_end(&mut self) {
        if !self.in_word {
            return;
        }

        let mut word = Word::new(&self.current_word_text);

        if let Some(ref lemma) = self.current_lemma {
            word = word.with_strongs(extract_strongs(lemma));
        }

        if let Some(ref morph_code) = self.current_morph {
            if let Some(morph) = parse_hebrew_morphology(morph_code) {
                word = word.with_morph(morph);
            }
        }

        self.words.push(word);
        self.in_word = false;
    }

    fn handle_verse_end(&mut self) {
        if self.current_verse == 0 || self.current_book.is_none() {
            return;
        }

        let reference = Reference::new(
            self.current_book.unwrap(),
            self.current_chapter,
            self.current_verse,
        );
        self.verses.push(Verse::new(reference, std::mem::take(&mut self.words)));
    }

    fn handle_text(&mut self, text: &str) {
        if self.in_word {
            self.current_word_text.push_str(text);
        }
    }

    fn finalize_chapter(&mut self) {
        if self.current_chapter > 0 && !self.verses.is_empty() {
            self.chapters.push(Chapter {
                number: self.current_chapter,
                verses: std::mem::take(&mut self.verses),
            });
        }
    }

    fn into_book(mut self) -> Result<Book> {
        self.finalize_chapter();

        let book_id = self
            .current_book
            .ok_or_else(|| ParseError::MissingField("book ID".to_string()))?;

        let mut book = Book::new(book_id, book_id.abbreviation());
        book.chapters = self.chapters;
        book.source = Some("OSIS".to_string());

        Ok(book)
    }
}

fn parse_osis_file(path: &Path) -> Result<Book> {
    let content = std::fs::read_to_string(path)?;
    let mut reader = Reader::from_str(&content);
    reader.config_mut().trim_text(true);

    let mut state = OsisParseState::new();
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => match e.name().as_ref() {
                b"div" => state.handle_div_start(e),
                b"chapter" => state.handle_chapter_start(e),
                b"verse" => state.handle_verse_start(e),
                b"w" => state.handle_word_start(e),
                _ => {}
            },
            Ok(Event::End(ref e)) => match e.name().as_ref() {
                b"w" => state.handle_word_end(),
                b"verse" => state.handle_verse_end(),
                _ => {}
            },
            Ok(Event::Text(e)) => {
                state.handle_text(&e.unescape().unwrap_or_default());
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(ParseError::Xml(e)),
            _ => {}
        }
        buf.clear();
    }

    state.into_book()
}

fn parse_osis_book_id(s: &str) -> Option<BookId> {
    match s.to_uppercase().as_str() {
        "GEN" | "GENESIS" => Some(BookId::Genesis),
        "EXO" | "EXOD" | "EXODUS" => Some(BookId::Exodus),
        "LEV" | "LEVITICUS" => Some(BookId::Leviticus),
        "NUM" | "NUMBERS" => Some(BookId::Numbers),
        "DEU" | "DEUT" | "DEUTERONOMY" => Some(BookId::Deuteronomy),
        "JOS" | "JOSH" | "JOSHUA" => Some(BookId::Joshua),
        "JDG" | "JUDG" | "JUDGES" => Some(BookId::Judges),
        "RUT" | "RUTH" => Some(BookId::Ruth),
        "1SA" | "1SAM" | "1 SAMUEL" => Some(BookId::Samuel1),
        "2SA" | "2SAM" | "2 SAMUEL" => Some(BookId::Samuel2),
        "1KI" | "1KGS" | "1 KINGS" => Some(BookId::Kings1),
        "2KI" | "2KGS" | "2 KINGS" => Some(BookId::Kings2),
        "1CH" | "1CHR" | "1 CHRONICLES" => Some(BookId::Chronicles1),
        "2CH" | "2CHR" | "2 CHRONICLES" => Some(BookId::Chronicles2),
        "EZR" | "EZRA" => Some(BookId::Ezra),
        "NEH" | "NEHEMIAH" => Some(BookId::Nehemiah),
        "EST" | "ESTH" | "ESTHER" => Some(BookId::Esther),
        "JOB" => Some(BookId::Job),
        "PSA" | "PS" | "PSALMS" => Some(BookId::Psalms),
        "PRO" | "PROV" | "PROVERBS" => Some(BookId::Proverbs),
        "ECC" | "ECCL" | "ECCLESIASTES" => Some(BookId::Ecclesiastes),
        "SNG" | "SONG" | "SONG OF SOLOMON" => Some(BookId::SongOfSolomon),
        "ISA" | "ISAIAH" => Some(BookId::Isaiah),
        "JER" | "JEREMIAH" => Some(BookId::Jeremiah),
        "LAM" | "LAMENTATIONS" => Some(BookId::Lamentations),
        "EZK" | "EZEK" | "EZEKIEL" => Some(BookId::Ezekiel),
        "DAN" | "DANIEL" => Some(BookId::Daniel),
        "HOS" | "HOSEA" => Some(BookId::Hosea),
        "JOL" | "JOEL" => Some(BookId::Joel),
        "AMO" | "AMOS" => Some(BookId::Amos),
        "OBA" | "OBAD" | "OBADIAH" => Some(BookId::Obadiah),
        "JON" | "JONAH" => Some(BookId::Jonah),
        "MIC" | "MICAH" => Some(BookId::Micah),
        "NAH" | "NAHUM" => Some(BookId::Nahum),
        "HAB" | "HABAKKUK" => Some(BookId::Habakkuk),
        "ZEP" | "ZEPH" | "ZEPHANIAH" => Some(BookId::Zephaniah),
        "HAG" | "HAGGAI" => Some(BookId::Haggai),
        "ZEC" | "ZECH" | "ZECHARIAH" => Some(BookId::Zechariah),
        "MAL" | "MALACHI" => Some(BookId::Malachi),
        _ => None,
    }
}

fn extract_strongs(lemma: &str) -> String {
    // OSIS lemmas might be like "strong:H1234" or "H1234"
    lemma
        .split(':')
        .last()
        .unwrap_or(lemma)
        .trim()
        .to_string()
}

fn parse_hebrew_morphology(code: &str) -> Option<Morphology> {
    // OSIS Hebrew morphology codes like "oshm:HNcmsa"
    let morph_code = code.split(':').last().unwrap_or(code);

    if morph_code.len() < 2 {
        return None;
    }

    let chars: Vec<char> = morph_code.chars().collect();

    // First char is language (H=Hebrew, A=Aramaic)
    // Second char is part of speech
    let part_of_speech = match chars[1] {
        'N' => PartOfSpeech::Noun,
        'V' => PartOfSpeech::Verb,
        'A' => PartOfSpeech::Adjective,
        'P' => PartOfSpeech::Pronoun,
        'D' => PartOfSpeech::Adverb,
        'C' => PartOfSpeech::Conjunction,
        'R' => PartOfSpeech::Preposition,
        'T' => PartOfSpeech::Particle,
        'I' => PartOfSpeech::Interjection,
        _ => return None,
    };

    let mut morph = Morphology {
        part_of_speech,
        person: None,
        number: None,
        gender: None,
        tense: None,
        voice: None,
        mood: None,
        case: None,
        hebrew_stem: None,
    };

    // Parse remaining fields based on POS
    if chars.len() >= 3 {
        parse_morphology_details(&chars[2..], &mut morph);
    }

    Some(morph)
}

fn parse_morphology_details(chars: &[char], morph: &mut Morphology) {
    let is_verb = morph.part_of_speech == PartOfSpeech::Verb;

    for (i, &c) in chars.iter().enumerate() {
        match c {
            // Gender
            'm' => morph.gender = Some(Gender::Masculine),
            'f' => morph.gender = Some(Gender::Feminine),
            'c' if i == 0 => morph.gender = Some(Gender::Common),

            // Number
            's' => morph.number = Some(GramNumber::Singular),
            'p' if !is_verb => morph.number = Some(GramNumber::Plural),
            'd' => morph.number = Some(GramNumber::Dual),

            // State (for nouns) - no-op, just recognized
            'a' => {}
            'c' if i > 0 => {}

            // Person (for verbs)
            '1' => morph.person = Some(Person::First),
            '2' => morph.person = Some(Person::Second),
            '3' => morph.person = Some(Person::Third),

            // Hebrew stems
            'q' => morph.hebrew_stem = Some(HebrewStem::Qal),
            'N' => morph.hebrew_stem = Some(HebrewStem::Niphal),
            'p' if is_verb => morph.hebrew_stem = Some(HebrewStem::Piel),
            'P' => morph.hebrew_stem = Some(HebrewStem::Pual),
            'h' => morph.hebrew_stem = Some(HebrewStem::Hiphil),
            'H' => morph.hebrew_stem = Some(HebrewStem::Hophal),
            't' => morph.hebrew_stem = Some(HebrewStem::Hithpael),

            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_osis_book_id() {
        assert_eq!(parse_osis_book_id("Gen"), Some(BookId::Genesis));
        assert_eq!(parse_osis_book_id("EXODUS"), Some(BookId::Exodus));
        assert_eq!(parse_osis_book_id("psa"), Some(BookId::Psalms));
    }

    #[test]
    fn test_extract_strongs() {
        assert_eq!(extract_strongs("strong:H1234"), "H1234");
        assert_eq!(extract_strongs("H5678"), "H5678");
    }
}
