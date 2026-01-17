use std::path::Path;

use quick_xml::events::Event;
use quick_xml::Reader;

use super::{ParseError, Parser, Result};
use crate::model::{
    Book, BookId, Case, Chapter, Gender, GramNumber, HebrewStem, Mood, Morphology, PartOfSpeech,
    Person, Reference, Tense, Verse, Word,
};

pub struct OsisParser;

impl OsisParser {
    pub fn new() -> Self {
        Self
    }

    fn parse_osis_file(&self, path: &Path) -> Result<Book> {
        let content = std::fs::read_to_string(path)?;
        let mut reader = Reader::from_str(&content);
        reader.config_mut().trim_text(true);

        let mut current_book: Option<BookId> = None;
        let mut current_chapter: u16 = 0;
        let mut current_verse: u16 = 0;
        let mut words: Vec<Word> = Vec::new();
        let mut verses: Vec<Verse> = Vec::new();
        let mut chapters: Vec<Chapter> = Vec::new();
        let mut in_word = false;
        let mut current_word_text = String::new();
        let mut current_lemma: Option<String> = None;
        let mut current_morph: Option<String> = None;

        let mut buf = Vec::new();

        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Start(ref e)) => match e.name().as_ref() {
                    b"div" => {
                        for attr in e.attributes().flatten() {
                            if attr.key.as_ref() == b"osisID" {
                                let id = String::from_utf8_lossy(&attr.value);
                                current_book = parse_osis_book_id(&id);
                            }
                        }
                    }
                    b"chapter" => {
                        for attr in e.attributes().flatten() {
                            if attr.key.as_ref() == b"osisID" {
                                let id = String::from_utf8_lossy(&attr.value);
                                if let Some(ch) = parse_chapter_from_osis_id(&id) {
                                    if current_chapter > 0 && !verses.is_empty() {
                                        chapters.push(Chapter {
                                            number: current_chapter,
                                            verses: std::mem::take(&mut verses),
                                        });
                                    }
                                    current_chapter = ch;
                                }
                            }
                        }
                    }
                    b"verse" => {
                        for attr in e.attributes().flatten() {
                            if attr.key.as_ref() == b"osisID" {
                                let id = String::from_utf8_lossy(&attr.value);
                                if let Some(v) = parse_verse_from_osis_id(&id) {
                                    current_verse = v;
                                }
                            }
                        }
                    }
                    b"w" => {
                        in_word = true;
                        current_word_text.clear();
                        current_lemma = None;
                        current_morph = None;

                        for attr in e.attributes().flatten() {
                            match attr.key.as_ref() {
                                b"lemma" => {
                                    current_lemma =
                                        Some(String::from_utf8_lossy(&attr.value).to_string());
                                }
                                b"morph" => {
                                    current_morph =
                                        Some(String::from_utf8_lossy(&attr.value).to_string());
                                }
                                _ => {}
                            }
                        }
                    }
                    _ => {}
                },
                Ok(Event::End(ref e)) => match e.name().as_ref() {
                    b"w" => {
                        if in_word {
                            let mut word = Word::new(&current_word_text);
                            if let Some(ref lemma) = current_lemma {
                                word = word.with_strongs(extract_strongs(lemma));
                            }
                            if let Some(ref morph_code) = current_morph {
                                if let Some(morph) = parse_hebrew_morphology(morph_code) {
                                    word = word.with_morph(morph);
                                }
                            }
                            words.push(word);
                            in_word = false;
                        }
                    }
                    b"verse" => {
                        if current_verse > 0 && current_book.is_some() {
                            let reference = Reference::new(
                                current_book.unwrap(),
                                current_chapter,
                                current_verse,
                            );
                            verses.push(Verse::new(reference, std::mem::take(&mut words)));
                        }
                    }
                    b"chapter" => {}
                    _ => {}
                },
                Ok(Event::Text(e)) => {
                    if in_word {
                        current_word_text.push_str(&e.unescape().unwrap_or_default());
                    }
                }
                Ok(Event::Eof) => break,
                Err(e) => return Err(ParseError::Xml(e)),
                _ => {}
            }
            buf.clear();
        }

        if current_chapter > 0 && !verses.is_empty() {
            chapters.push(Chapter {
                number: current_chapter,
                verses,
            });
        }

        let book_id =
            current_book.ok_or_else(|| ParseError::MissingField("book ID".to_string()))?;
        let mut book = Book::new(book_id, book_id.abbreviation());
        book.chapters = chapters;
        book.source = Some("OSIS".to_string());

        Ok(book)
    }
}

impl Default for OsisParser {
    fn default() -> Self {
        Self::new()
    }
}

impl Parser for OsisParser {
    fn parse_file(&self, path: &Path) -> Result<Book> {
        self.parse_osis_file(path)
    }

    fn parse_directory(&self, path: &Path) -> Result<Vec<Book>> {
        let mut books = Vec::new();

        for entry in std::fs::read_dir(path)? {
            let entry = entry?;
            let file_path = entry.path();

            if file_path.extension().map_or(false, |ext| ext == "xml") {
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

fn parse_osis_book_id(id: &str) -> Option<BookId> {
    match id.to_lowercase().as_str() {
        "gen" | "genesis" => Some(BookId::Genesis),
        "exod" | "exodus" => Some(BookId::Exodus),
        "lev" | "leviticus" => Some(BookId::Leviticus),
        "num" | "numbers" => Some(BookId::Numbers),
        "deut" | "deuteronomy" => Some(BookId::Deuteronomy),
        "josh" | "joshua" => Some(BookId::Joshua),
        "judg" | "judges" => Some(BookId::Judges),
        "ruth" => Some(BookId::Ruth),
        "1sam" => Some(BookId::Samuel1),
        "2sam" => Some(BookId::Samuel2),
        "1kgs" => Some(BookId::Kings1),
        "2kgs" => Some(BookId::Kings2),
        "isa" | "isaiah" => Some(BookId::Isaiah),
        "jer" | "jeremiah" => Some(BookId::Jeremiah),
        "ezek" | "ezekiel" => Some(BookId::Ezekiel),
        "hos" | "hosea" => Some(BookId::Hosea),
        "joel" => Some(BookId::Joel),
        "amos" => Some(BookId::Amos),
        "obad" | "obadiah" => Some(BookId::Obadiah),
        "jonah" => Some(BookId::Jonah),
        "mic" | "micah" => Some(BookId::Micah),
        "nah" | "nahum" => Some(BookId::Nahum),
        "hab" | "habakkuk" => Some(BookId::Habakkuk),
        "zeph" | "zephaniah" => Some(BookId::Zephaniah),
        "hag" | "haggai" => Some(BookId::Haggai),
        "zech" | "zechariah" => Some(BookId::Zechariah),
        "mal" | "malachi" => Some(BookId::Malachi),
        "ps" | "psalms" => Some(BookId::Psalms),
        "prov" | "proverbs" => Some(BookId::Proverbs),
        "job" => Some(BookId::Job),
        "song" => Some(BookId::SongOfSolomon),
        "lam" | "lamentations" => Some(BookId::Lamentations),
        "eccl" | "ecclesiastes" => Some(BookId::Ecclesiastes),
        "esth" | "esther" => Some(BookId::Esther),
        "dan" | "daniel" => Some(BookId::Daniel),
        "ezra" => Some(BookId::Ezra),
        "neh" | "nehemiah" => Some(BookId::Nehemiah),
        "1chr" => Some(BookId::Chronicles1),
        "2chr" => Some(BookId::Chronicles2),
        _ => None,
    }
}

fn parse_chapter_from_osis_id(id: &str) -> Option<u16> {
    // Format: "Book.Chapter" e.g., "Gen.1"
    id.split('.').nth(1)?.parse().ok()
}

fn parse_verse_from_osis_id(id: &str) -> Option<u16> {
    // Format: "Book.Chapter.Verse" e.g., "Gen.1.1"
    id.split('.').nth(2)?.parse().ok()
}

fn extract_strongs(lemma: &str) -> String {
    // OSIS format: "strong:H1234" or "strong:G5678"
    lemma
        .split_whitespace()
        .find(|s| s.starts_with("strong:"))
        .map(|s| s.trim_start_matches("strong:"))
        .unwrap_or(lemma)
        .to_string()
}

/// Parse OSHM (Open Scriptures Hebrew Morphology) codes
/// Format: Language + POS + details, e.g., "HVqp3ms", "HNcfsa", "HR/Ncmpa"
fn parse_hebrew_morphology(code: &str) -> Option<Morphology> {
    // Handle compound codes like "HTd/Ncmpa" (article + noun)
    // Take the last segment for primary morphology
    let segment = code.split('/').last()?;

    // Detect language prefix (H=Hebrew, A=Aramaic)
    let chars: Vec<char> = segment.chars().collect();
    if chars.is_empty() {
        return None;
    }

    let is_aramaic = chars[0] == 'A';
    let start_idx = if chars[0] == 'H' || chars[0] == 'A' {
        1
    } else {
        0
    };

    if start_idx >= chars.len() {
        return None;
    }

    let pos_char = chars[start_idx];
    let details: Vec<char> = chars[start_idx + 1..].to_vec();

    let part_of_speech = match pos_char {
        'N' => PartOfSpeech::Noun,
        'V' => PartOfSpeech::Verb,
        'A' => PartOfSpeech::Adjective,
        'R' => PartOfSpeech::Preposition,
        'C' => PartOfSpeech::Conjunction,
        'P' => PartOfSpeech::Pronoun,
        'D' => PartOfSpeech::Adverb,
        'T' => PartOfSpeech::Particle, // Particles include article, object marker, etc.
        'S' => PartOfSpeech::Pronoun,  // Suffix pronouns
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

    // Parse based on POS
    match pos_char {
        'V' => {
            // Verb: stem, tense, person, gender, number
            // e.g., "qp3ms" = qal, perfect, 3rd, masculine, singular
            if !details.is_empty() {
                morph.hebrew_stem = if is_aramaic {
                    // Aramaic stems
                    match details[0] {
                        'q' => Some(HebrewStem::Peal),    // Aramaic Peal = Hebrew Qal
                        'D' => Some(HebrewStem::Pael),    // Aramaic Pael = Hebrew Piel
                        'h' => Some(HebrewStem::Aphel),   // Aramaic Aphel/Haphel = Hebrew Hiphil
                        'H' => Some(HebrewStem::Hophal),  // Aramaic Hophal
                        't' => Some(HebrewStem::Ithpeel), // Aramaic Ithpeel = reflexive
                        'M' => Some(HebrewStem::Ithpaal), // Aramaic Ithpaal
                        's' => Some(HebrewStem::Shaphel), // Aramaic Shaphel = causative
                        _ => None,
                    }
                } else {
                    // Hebrew stems
                    match details[0] {
                        'q' => Some(HebrewStem::Qal),
                        'N' => Some(HebrewStem::Niphal),
                        'p' => Some(HebrewStem::Piel),
                        'P' => Some(HebrewStem::Pual),
                        'h' => Some(HebrewStem::Hiphil),
                        'H' => Some(HebrewStem::Hophal),
                        't' => Some(HebrewStem::Hithpael),
                        _ => None,
                    }
                };
            }
            if details.len() > 1 {
                morph.tense = match details[1] {
                    'p' => Some(Tense::Qatal),     // Perfect
                    'i' => Some(Tense::Yiqtol),    // Imperfect
                    'w' => Some(Tense::Wayyiqtol), // Wayyiqtol
                    'c' => Some(Tense::Weqatal),   // Weqatal (consecutive perfect)
                    'a' => Some(Tense::Qatal),     // Participle active (use Qatal as placeholder)
                    's' => Some(Tense::Qatal),     // Participle passive
                    'v' => None,                   // Imperative
                    'r' => None,                   // Infinitive construct
                    'o' => None,                   // Infinitive absolute
                    _ => None,
                };
                // Check for mood from aspect code
                morph.mood = match details[1] {
                    'v' => Some(Mood::Imperative),
                    'r' => Some(Mood::Infinitive),
                    'a' | 's' => Some(Mood::Participle),
                    _ => Some(Mood::Indicative),
                };
            }
            if details.len() > 2 {
                morph.person = match details[2] {
                    '1' => Some(Person::First),
                    '2' => Some(Person::Second),
                    '3' => Some(Person::Third),
                    _ => None,
                };
            }
            if details.len() > 3 {
                morph.gender = match details[3] {
                    'm' => Some(Gender::Masculine),
                    'f' => Some(Gender::Feminine),
                    'c' => Some(Gender::Common),
                    _ => None,
                };
            }
            if details.len() > 4 {
                morph.number = match details[4] {
                    's' => Some(GramNumber::Singular),
                    'p' => Some(GramNumber::Plural),
                    'd' => Some(GramNumber::Dual),
                    _ => None,
                };
            }
        }
        'N' | 'A' => {
            // Noun/Adjective: type, gender, number, state
            // e.g., "cfsa" = common, feminine, singular, absolute
            let mut idx = 0;

            // Skip type (c=common, p=proper)
            if !details.is_empty() && (details[0] == 'c' || details[0] == 'p') {
                idx = 1;
            }

            if idx < details.len() {
                morph.gender = match details[idx] {
                    'm' => Some(Gender::Masculine),
                    'f' => Some(Gender::Feminine),
                    'c' => Some(Gender::Common),
                    'b' => Some(Gender::Common), // both
                    _ => None,
                };
                idx += 1;
            }
            if idx < details.len() {
                morph.number = match details[idx] {
                    's' => Some(GramNumber::Singular),
                    'p' => Some(GramNumber::Plural),
                    'd' => Some(GramNumber::Dual),
                    _ => None,
                };
                idx += 1;
            }
            if idx < details.len() {
                morph.case = match details[idx] {
                    'a' => Some(Case::Absolute),
                    'c' => Some(Case::Construct),
                    _ => None,
                };
            }
        }
        'P' | 'S' => {
            // Pronoun: type, person, gender, number
            let mut idx = 0;

            // Skip pronoun type
            if !details.is_empty() {
                idx = 1;
            }

            if idx < details.len() {
                morph.person = match details[idx] {
                    '1' => Some(Person::First),
                    '2' => Some(Person::Second),
                    '3' => Some(Person::Third),
                    _ => None,
                };
                idx += 1;
            }
            if idx < details.len() {
                morph.gender = match details[idx] {
                    'm' => Some(Gender::Masculine),
                    'f' => Some(Gender::Feminine),
                    'c' => Some(Gender::Common),
                    _ => None,
                };
                idx += 1;
            }
            if idx < details.len() {
                morph.number = match details[idx] {
                    's' => Some(GramNumber::Singular),
                    'p' => Some(GramNumber::Plural),
                    _ => None,
                };
            }
        }
        _ => {
            // For particles, prepositions, conjunctions, etc. - just part of speech is enough
        }
    }

    Some(morph)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_osis_book_id() {
        assert_eq!(parse_osis_book_id("Gen"), Some(BookId::Genesis));
        assert_eq!(parse_osis_book_id("1Sam"), Some(BookId::Samuel1));
    }

    #[test]
    fn test_parse_chapter_from_osis_id() {
        assert_eq!(parse_chapter_from_osis_id("Gen.1"), Some(1));
        assert_eq!(parse_chapter_from_osis_id("Ps.119"), Some(119));
    }

    #[test]
    fn test_extract_strongs() {
        assert_eq!(extract_strongs("strong:H1234"), "H1234");
        assert_eq!(extract_strongs("strong:G5678 other:stuff"), "G5678");
    }

    #[test]
    fn test_parse_hebrew_morphology_verb() {
        // HVqp3ms = Hebrew Verb, Qal, Perfect, 3rd, Masculine, Singular
        let morph = parse_hebrew_morphology("HVqp3ms").unwrap();
        assert_eq!(morph.part_of_speech, PartOfSpeech::Verb);
        assert_eq!(morph.hebrew_stem, Some(HebrewStem::Qal));
        assert_eq!(morph.tense, Some(Tense::Qatal));
        assert_eq!(morph.person, Some(Person::Third));
        assert_eq!(morph.gender, Some(Gender::Masculine));
        assert_eq!(morph.number, Some(GramNumber::Singular));
    }

    #[test]
    fn test_parse_hebrew_morphology_noun() {
        // HNcfsa = Hebrew Noun, Common, Feminine, Singular, Absolute
        let morph = parse_hebrew_morphology("HNcfsa").unwrap();
        assert_eq!(morph.part_of_speech, PartOfSpeech::Noun);
        assert_eq!(morph.gender, Some(Gender::Feminine));
        assert_eq!(morph.number, Some(GramNumber::Singular));
        assert_eq!(morph.case, Some(Case::Absolute));
    }

    #[test]
    fn test_parse_hebrew_morphology_compound() {
        // HTd/Ncmpa = Article + Noun, Common, Masculine, Plural, Absolute
        let morph = parse_hebrew_morphology("HTd/Ncmpa").unwrap();
        assert_eq!(morph.part_of_speech, PartOfSpeech::Noun);
        assert_eq!(morph.gender, Some(Gender::Masculine));
        assert_eq!(morph.number, Some(GramNumber::Plural));
        assert_eq!(morph.case, Some(Case::Absolute));
    }

    #[test]
    fn test_parse_aramaic_morphology_verb() {
        // AVqv2ms = Aramaic Verb, Peal, Imperative, 2nd, Masculine, Singular
        let morph = parse_hebrew_morphology("AVqv2ms").unwrap();
        assert_eq!(morph.part_of_speech, PartOfSpeech::Verb);
        assert_eq!(morph.hebrew_stem, Some(HebrewStem::Peal)); // Aramaic Peal, not Hebrew Qal
        assert_eq!(morph.person, Some(Person::Second));
        assert_eq!(morph.gender, Some(Gender::Masculine));
        assert_eq!(morph.number, Some(GramNumber::Singular));
    }

    #[test]
    fn test_parse_aramaic_morphology_noun() {
        // ANcmsd = Aramaic Noun, Common, Masculine, Singular, Determined
        let morph = parse_hebrew_morphology("ANcmsd").unwrap();
        assert_eq!(morph.part_of_speech, PartOfSpeech::Noun);
        assert_eq!(morph.gender, Some(Gender::Masculine));
        assert_eq!(morph.number, Some(GramNumber::Singular));
    }
}
