//! Septuagint (LXX) parser.
//!
//! Parses Swete's Septuagint from CSV format.

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use crate::model::{Book, BookId, Chapter, Reference, Verse, Word};

use super::{ParseError, Parser, Result};

/// Parse LXX book references like "Gen.1:1" to (BookId, chapter, verse)
fn parse_lxx_reference(s: &str) -> Option<(BookId, u16, u16)> {
    // Format: Book.Chapter:Verse
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() != 2 {
        return None;
    }

    let book = lxx_book_to_id(parts[0])?;
    let cv: Vec<&str> = parts[1].split(':').collect();
    if cv.len() != 2 {
        return None;
    }

    let chapter: u16 = cv[0].parse().ok()?;
    let verse: u16 = cv[1].parse().ok()?;

    Some((book, chapter, verse))
}

fn lxx_book_to_id(name: &str) -> Option<BookId> {
    match name {
        "Gen" => Some(BookId::Genesis),
        "Exod" => Some(BookId::Exodus),
        "Lev" => Some(BookId::Leviticus),
        "Num" => Some(BookId::Numbers),
        "Deut" => Some(BookId::Deuteronomy),
        "Josh" | "JoshB" => Some(BookId::Joshua),
        "JudgB" | "Judg" => Some(BookId::Judges),
        "Ruth" => Some(BookId::Ruth),
        "1Sam" | "1Kgdms" => Some(BookId::Samuel1),
        "2Sam" | "2Kgdms" => Some(BookId::Samuel2),
        "1Kgs" | "3Kgdms" => Some(BookId::Kings1),
        "2Kgs" | "4Kgdms" => Some(BookId::Kings2),
        "1Chr" | "1Par" => Some(BookId::Chronicles1),
        "2Chr" | "2Par" => Some(BookId::Chronicles2),
        "1Esd" | "1Esdr" => Some(BookId::Esdras1),
        "2Esd" | "2Esdr" | "EsdB" => Some(BookId::Esdras2),
        "Ezra" | "Esdr" => Some(BookId::Ezra),
        "Neh" => Some(BookId::Nehemiah),
        "Esth" => Some(BookId::Esther),
        "Jdt" | "Judith" => Some(BookId::Judith),
        "Tob" | "Tobit" => Some(BookId::Tobit),
        "1Macc" => Some(BookId::Maccabees1),
        "2Macc" => Some(BookId::Maccabees2),
        "3Macc" => Some(BookId::Maccabees3),
        "4Macc" => Some(BookId::Maccabees4),
        "Ps" | "Pss" => Some(BookId::Psalms),
        "Odes" => Some(BookId::Psalm151), // Close enough
        "Prov" => Some(BookId::Proverbs),
        "Eccl" | "Qoh" => Some(BookId::Ecclesiastes),
        "Song" | "Cant" => Some(BookId::SongOfSolomon),
        "Job" => Some(BookId::Job),
        "Wis" | "Wisd" => Some(BookId::WisdomOfSolomon),
        "Sir" | "Sirach" => Some(BookId::Sirach),
        "PsSol" => Some(BookId::Psalm151), // Psalms of Solomon
        "Hos" => Some(BookId::Hosea),
        "Amos" => Some(BookId::Amos),
        "Mic" => Some(BookId::Micah),
        "Joel" => Some(BookId::Joel),
        "Obad" => Some(BookId::Obadiah),
        "Jonah" => Some(BookId::Jonah),
        "Nah" => Some(BookId::Nahum),
        "Hab" => Some(BookId::Habakkuk),
        "Zeph" => Some(BookId::Zephaniah),
        "Hag" => Some(BookId::Haggai),
        "Zech" => Some(BookId::Zechariah),
        "Mal" => Some(BookId::Malachi),
        "Isa" => Some(BookId::Isaiah),
        "Jer" => Some(BookId::Jeremiah),
        "Bar" | "Baruch" => Some(BookId::Baruch),
        "Lam" => Some(BookId::Lamentations),
        "EpJer" => Some(BookId::LetterOfJeremiah),
        "Ezek" => Some(BookId::Ezekiel),
        "Dan" | "DanTh" | "DanOG" => Some(BookId::Daniel),
        "Sus" | "Susanna" => Some(BookId::Susanna),
        "Bel" => Some(BookId::BelAndTheDragon),
        _ => None,
    }
}

fn book_title(id: BookId) -> &'static str {
    match id {
        BookId::Genesis => "Genesis (LXX)",
        BookId::Exodus => "Exodus (LXX)",
        BookId::Leviticus => "Leviticus (LXX)",
        BookId::Numbers => "Numbers (LXX)",
        BookId::Deuteronomy => "Deuteronomy (LXX)",
        BookId::Joshua => "Joshua (LXX)",
        BookId::Judges => "Judges (LXX)",
        BookId::Ruth => "Ruth (LXX)",
        BookId::Samuel1 => "1 Samuel (LXX)",
        BookId::Samuel2 => "2 Samuel (LXX)",
        BookId::Kings1 => "1 Kings (LXX)",
        BookId::Kings2 => "2 Kings (LXX)",
        BookId::Chronicles1 => "1 Chronicles (LXX)",
        BookId::Chronicles2 => "2 Chronicles (LXX)",
        BookId::Psalms => "Psalms (LXX)",
        BookId::Proverbs => "Proverbs (LXX)",
        BookId::Ecclesiastes => "Ecclesiastes (LXX)",
        BookId::SongOfSolomon => "Song of Solomon (LXX)",
        BookId::Job => "Job (LXX)",
        BookId::Isaiah => "Isaiah (LXX)",
        BookId::Jeremiah => "Jeremiah (LXX)",
        BookId::Lamentations => "Lamentations (LXX)",
        BookId::Ezekiel => "Ezekiel (LXX)",
        BookId::Daniel => "Daniel (LXX)",
        BookId::Hosea => "Hosea (LXX)",
        BookId::Joel => "Joel (LXX)",
        BookId::Amos => "Amos (LXX)",
        BookId::Obadiah => "Obadiah (LXX)",
        BookId::Jonah => "Jonah (LXX)",
        BookId::Micah => "Micah (LXX)",
        BookId::Nahum => "Nahum (LXX)",
        BookId::Habakkuk => "Habakkuk (LXX)",
        BookId::Zephaniah => "Zephaniah (LXX)",
        BookId::Haggai => "Haggai (LXX)",
        BookId::Zechariah => "Zechariah (LXX)",
        BookId::Malachi => "Malachi (LXX)",
        BookId::Tobit => "Tobit",
        BookId::Judith => "Judith",
        BookId::WisdomOfSolomon => "Wisdom of Solomon",
        BookId::Sirach => "Sirach",
        BookId::Baruch => "Baruch",
        BookId::LetterOfJeremiah => "Letter of Jeremiah",
        BookId::Susanna => "Susanna",
        BookId::BelAndTheDragon => "Bel and the Dragon",
        BookId::Maccabees1 => "1 Maccabees",
        BookId::Maccabees2 => "2 Maccabees",
        BookId::Maccabees3 => "3 Maccabees",
        BookId::Maccabees4 => "4 Maccabees",
        _ => "Unknown (LXX)",
    }
}

pub struct LxxParser;

impl LxxParser {
    pub fn new() -> Self {
        Self
    }

    fn load_versification(&self, path: &Path) -> Result<HashMap<usize, (BookId, u16, u16)>> {
        let file = File::open(path)?;
        let reader = BufReader::new(file);
        let mut map = HashMap::new();

        for line in reader.lines() {
            let line = line?;
            let parts: Vec<&str> = line.split('\t').collect();
            if parts.len() < 2 {
                continue;
            }

            let word_num: usize = match parts[0].parse() {
                Ok(n) => n,
                Err(_) => continue,
            };

            if let Some((book, chapter, verse)) = parse_lxx_reference(parts[1]) {
                map.insert(word_num, (book, chapter, verse));
            }
        }

        Ok(map)
    }

    fn load_words(&self, path: &Path) -> Result<Vec<(usize, String)>> {
        let file = File::open(path)?;
        let reader = BufReader::new(file);
        let mut words = Vec::new();

        for line in reader.lines() {
            let line = line?;
            let parts: Vec<&str> = line.split('\t').collect();
            if parts.len() < 2 {
                continue;
            }

            let word_num: usize = match parts[0].parse() {
                Ok(n) => n,
                Err(_) => continue,
            };

            words.push((word_num, parts[1].to_string()));
        }

        Ok(words)
    }
}

impl Default for LxxParser {
    fn default() -> Self {
        Self::new()
    }
}

impl Parser for LxxParser {
    fn parse_file(&self, _path: &Path) -> Result<Book> {
        Err(ParseError::InvalidFormat(
            "LXX must be parsed as directory".to_string(),
        ))
    }

    fn parse_directory(&self, path: &Path) -> Result<Vec<Book>> {
        let versification_path = path.join("lxx-swete/00-Swete_versification.csv");
        let words_path = path.join("lxx-swete/01-Swete_word_with_punctuations.csv");

        if !versification_path.exists() || !words_path.exists() {
            return Ok(Vec::new());
        }

        let versification = self.load_versification(&versification_path)?;
        let words = self.load_words(&words_path)?;

        // Build verses: map (book, chapter, verse) -> words
        let mut verse_words: HashMap<(BookId, u16, u16), Vec<String>> = HashMap::new();
        let mut current_ref: Option<(BookId, u16, u16)> = None;

        for (word_num, word_text) in words {
            // Check if this word starts a new verse
            if let Some(&ref_tuple) = versification.get(&word_num) {
                current_ref = Some(ref_tuple);
            }

            if let Some(ref_tuple) = current_ref {
                verse_words.entry(ref_tuple).or_default().push(word_text);
            }
        }

        // Group by book
        let mut book_chapters: HashMap<BookId, HashMap<u16, Vec<Verse>>> = HashMap::new();

        for ((book_id, chapter, verse_num), word_texts) in verse_words {
            let words: Vec<Word> = word_texts
                .into_iter()
                .map(|text| Word {
                    text,
                    lemma: None,
                    strongs: None,
                    morph: None,
                    variants: Vec::new(),
                    gloss: None,
                    transliteration: None,
                })
                .collect();

            let verse = Verse::new(Reference::new(book_id, chapter, verse_num), words);

            book_chapters
                .entry(book_id)
                .or_default()
                .entry(chapter)
                .or_default()
                .push(verse);
        }

        // Convert to books
        let mut books: Vec<Book> = book_chapters
            .into_iter()
            .map(|(book_id, chapters_map)| {
                let mut chapter_nums: Vec<_> = chapters_map.keys().copied().collect();
                chapter_nums.sort();

                let chapters: Vec<Chapter> = chapter_nums
                    .into_iter()
                    .filter_map(|num| {
                        chapters_map.get(&num).map(|verses| {
                            let mut verses = verses.clone();
                            verses.sort_by_key(|v| v.reference.verse);
                            Chapter {
                                number: num,
                                verses,
                            }
                        })
                    })
                    .collect();

                Book {
                    id: book_id,
                    title: book_title(book_id).to_string(),
                    chapters,
                    source: Some("Septuagint (LXX)".to_string()),
                }
            })
            .collect();

        // Sort books
        books.sort_by_key(|b| lxx_book_order(b.id));

        Ok(books)
    }
}

fn lxx_book_order(id: BookId) -> u8 {
    match id {
        BookId::Genesis => 1,
        BookId::Exodus => 2,
        BookId::Leviticus => 3,
        BookId::Numbers => 4,
        BookId::Deuteronomy => 5,
        BookId::Joshua => 6,
        BookId::Judges => 7,
        BookId::Ruth => 8,
        BookId::Samuel1 => 9,
        BookId::Samuel2 => 10,
        BookId::Kings1 => 11,
        BookId::Kings2 => 12,
        BookId::Chronicles1 => 13,
        BookId::Chronicles2 => 14,
        BookId::Esdras1 => 15,
        BookId::Ezra => 16,
        BookId::Nehemiah => 17,
        BookId::Esther => 18,
        BookId::Judith => 19,
        BookId::Tobit => 20,
        BookId::Maccabees1 => 21,
        BookId::Maccabees2 => 22,
        BookId::Maccabees3 => 23,
        BookId::Maccabees4 => 24,
        BookId::Psalms => 25,
        BookId::Proverbs => 26,
        BookId::Ecclesiastes => 27,
        BookId::SongOfSolomon => 28,
        BookId::Job => 29,
        BookId::WisdomOfSolomon => 30,
        BookId::Sirach => 31,
        BookId::Hosea => 32,
        BookId::Amos => 33,
        BookId::Micah => 34,
        BookId::Joel => 35,
        BookId::Obadiah => 36,
        BookId::Jonah => 37,
        BookId::Nahum => 38,
        BookId::Habakkuk => 39,
        BookId::Zephaniah => 40,
        BookId::Haggai => 41,
        BookId::Zechariah => 42,
        BookId::Malachi => 43,
        BookId::Isaiah => 44,
        BookId::Jeremiah => 45,
        BookId::Baruch => 46,
        BookId::Lamentations => 47,
        BookId::LetterOfJeremiah => 48,
        BookId::Ezekiel => 49,
        BookId::Daniel => 50,
        BookId::Susanna => 51,
        BookId::BelAndTheDragon => 52,
        _ => 255,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_lxx_reference() {
        let (book, ch, vs) = parse_lxx_reference("Gen.1:1").unwrap();
        assert_eq!(book, BookId::Genesis);
        assert_eq!(ch, 1);
        assert_eq!(vs, 1);
    }

    #[test]
    fn test_lxx_book_to_id() {
        assert_eq!(lxx_book_to_id("Gen"), Some(BookId::Genesis));
        assert_eq!(lxx_book_to_id("Ps"), Some(BookId::Psalms));
        assert_eq!(lxx_book_to_id("Wis"), Some(BookId::WisdomOfSolomon));
    }
}
