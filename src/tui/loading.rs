use std::collections::HashMap;
use std::path::Path;

use anyhow::Result;

use crate::model::{Book, BookId};
use crate::notes::NoteIndex;
use crate::parse::{ByzantineParser, GlossIndex, LxxParser, NagHammadiParser, OsisParser, Parser};

/// Load all available books from the library directory
pub fn load_books(lib_dir: &Path) -> Result<Vec<Book>> {
    let mut book_map: HashMap<BookId, Book> = HashMap::new();

    load_oshb(&mut book_map, lib_dir);
    load_byzantine(&mut book_map, lib_dir);
    load_lxx(&mut book_map, lib_dir);
    load_nag_hammadi(&mut book_map, lib_dir);

    let mut books: Vec<Book> = book_map.into_values().collect();
    books.sort_by_key(|b| book_order(&b.id));

    tracing::info!("Total: {} unique books", books.len());
    Ok(books)
}

fn load_oshb(book_map: &mut HashMap<BookId, Book>, lib_dir: &Path) {
    let oshb_path = lib_dir.join("oshb/wlc");
    if !oshb_path.exists() {
        return;
    }

    let parser = OsisParser::new();
    match parser.parse_directory(&oshb_path) {
        Ok(parsed) => {
            tracing::info!("Loaded {} OT books from OSHB", parsed.len());
            for book in parsed {
                book_map.entry(book.id).or_insert(book);
            }
        }
        Err(e) => tracing::warn!("Failed to load OSHB: {}", e),
    }
}

fn load_byzantine(book_map: &mut HashMap<BookId, Book>, lib_dir: &Path) {
    let parser = ByzantineParser::new();
    match parser.parse_directory(lib_dir) {
        Ok(parsed) => {
            tracing::info!("Loaded {} NT books from Byzantine", parsed.len());
            for book in parsed {
                book_map.entry(book.id).or_insert(book);
            }
        }
        Err(e) => tracing::warn!("Failed to load Byzantine: {}", e),
    }
}

fn load_lxx(book_map: &mut HashMap<BookId, Book>, lib_dir: &Path) {
    let parser = LxxParser::new();
    match parser.parse_directory(lib_dir) {
        Ok(parsed) => {
            let before = book_map.len();
            for book in parsed {
                book_map.entry(book.id).or_insert(book);
            }
            tracing::info!("Added {} books from LXX", book_map.len() - before);
        }
        Err(e) => tracing::warn!("Failed to load LXX: {}", e),
    }
}

fn load_nag_hammadi(book_map: &mut HashMap<BookId, Book>, lib_dir: &Path) {
    let parser = NagHammadiParser::new();
    match parser.parse_directory(lib_dir) {
        Ok(parsed) => {
            tracing::info!("Loaded {} Nag Hammadi texts", parsed.len());
            for book in parsed {
                book_map.entry(book.id).or_insert(book);
            }
        }
        Err(e) => tracing::warn!("Failed to load Nag Hammadi: {}", e),
    }
}

/// Load word glosses from the Hebrew Bible data
pub fn load_glosses(lib_dir: &Path) -> GlossIndex {
    let gloss_path = lib_dir.join("open-hebrew-bible/BHSA-with-extended-features.csv.zip");
    if !gloss_path.exists() {
        return GlossIndex::new();
    }

    match GlossIndex::load_from_zip(&gloss_path) {
        Ok(index) => {
            tracing::info!("Loaded {} glosses", index.len());
            index
        }
        Err(e) => {
            tracing::warn!("Failed to load glosses: {}", e);
            GlossIndex::new()
        }
    }
}

/// Load user notes
pub fn load_notes(_lib_dir: &Path) -> NoteIndex {
    let notes_path = Path::new("notes");
    if notes_path.exists() {
        let index = crate::notes::load_notes(notes_path);
        tracing::info!("Loaded {} notes", index.len());
        index
    } else {
        NoteIndex::default()
    }
}

/// Get the canonical ordering for a book
pub fn book_order(id: &BookId) -> u8 {
    match id {
        // Old Testament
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
        BookId::Ezra => 15,
        BookId::Nehemiah => 16,
        BookId::Esther => 17,
        BookId::Job => 18,
        BookId::Psalms => 19,
        BookId::Proverbs => 20,
        BookId::Ecclesiastes => 21,
        BookId::SongOfSolomon => 22,
        BookId::Isaiah => 23,
        BookId::Jeremiah => 24,
        BookId::Lamentations => 25,
        BookId::Ezekiel => 26,
        BookId::Daniel => 27,
        BookId::Hosea => 28,
        BookId::Joel => 29,
        BookId::Amos => 30,
        BookId::Obadiah => 31,
        BookId::Jonah => 32,
        BookId::Micah => 33,
        BookId::Nahum => 34,
        BookId::Habakkuk => 35,
        BookId::Zephaniah => 36,
        BookId::Haggai => 37,
        BookId::Zechariah => 38,
        BookId::Malachi => 39,

        // New Testament
        BookId::Matthew => 40,
        BookId::Mark => 41,
        BookId::Luke => 42,
        BookId::John => 43,
        BookId::Acts => 44,
        BookId::Romans => 45,
        BookId::Corinthians1 => 46,
        BookId::Corinthians2 => 47,
        BookId::Galatians => 48,
        BookId::Ephesians => 49,
        BookId::Philippians => 50,
        BookId::Colossians => 51,
        BookId::Thessalonians1 => 52,
        BookId::Thessalonians2 => 53,
        BookId::Timothy1 => 54,
        BookId::Timothy2 => 55,
        BookId::Titus => 56,
        BookId::Philemon => 57,
        BookId::Hebrews => 58,
        BookId::James => 59,
        BookId::Peter1 => 60,
        BookId::Peter2 => 61,
        BookId::John1 => 62,
        BookId::John2 => 63,
        BookId::John3 => 64,
        BookId::Jude => 65,
        BookId::Revelation => 66,

        // Nag Hammadi (Codex order)
        BookId::PrayerOfApostlePaul => 101,
        BookId::ApocryphonOfJames => 102,
        BookId::GospelOfTruth => 103,
        BookId::TreatiseOnResurrection => 104,
        BookId::TripartiteTractate => 105,
        BookId::ApocryphonOfJohn => 106,
        BookId::GospelOfThomas => 107,
        BookId::GospelOfPhilip => 108,
        BookId::HypostasisOfArchons => 109,
        BookId::OnOriginOfWorld => 110,
        BookId::ExegesisOnSoul => 111,
        BookId::BookOfThomasContender => 112,
        BookId::GospelOfEgyptians => 113,
        BookId::EugnostosBlessed => 114,
        BookId::SophiaOfJesusChrist => 115,
        BookId::DialogueOfSavior => 116,
        BookId::ApocalypseOfPaul => 117,
        BookId::FirstApocalypseOfJames => 118,
        BookId::SecondApocalypseOfJames => 119,
        BookId::ApocalypseOfAdam => 120,
        BookId::ActsOfPeterTwelveApostles => 121,
        BookId::ThunderPerfectMind => 122,
        BookId::AuthoritativeTeaching => 123,
        BookId::ConceptOfGreatPower => 124,
        BookId::DiscourseOnEighthNinth => 125,
        BookId::PrayerOfThanksgiving => 126,
        BookId::AsclepiusExcerpt => 127,
        BookId::ParaphraseOfShem => 128,
        BookId::SecondTreatiseGreatSeth => 129,
        BookId::ApocalypseOfPeter => 130,
        BookId::TeachingsOfSilvanus => 131,
        BookId::ThreeStelesSeth => 132,
        BookId::Zostrianos => 133,
        BookId::LetterOfPeterToPhilip => 134,
        BookId::Melchizedek => 135,
        BookId::ThoughtOfNorea => 136,
        BookId::TestimonyOfTruth => 137,
        BookId::Marsanes => 138,
        BookId::InterpretationOfKnowledge => 139,
        BookId::ValentinianExposition => 140,
        BookId::Allogenes => 141,
        BookId::Hypsiphrone => 142,
        BookId::SentencesOfSextus => 143,
        BookId::TrimorphicProtennoia => 144,
        BookId::GospelOfMary => 150,
        BookId::PistisSOphia => 151,

        _ => 200,
    }
}
