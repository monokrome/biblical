use std::path::Path;

use super::{ParseError, Parser, Result};
use crate::model::{Book, BookId, Chapter, Reference, Verse, Word};

/// Parser for Nag Hammadi plain text files
pub struct NagHammadiParser;

impl NagHammadiParser {
    pub fn new() -> Self {
        Self
    }

    /// Parse a single Nag Hammadi text file
    fn parse_nh_file(&self, path: &Path) -> Result<Option<Book>> {
        let filename = path
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| super::ParseError::InvalidFormat("invalid filename".into()))?;

        // Parse filename: "009,NH,StThomas,The Gospel of Thomas,Stephen Patterson and Marvin Meyer"
        let parts: Vec<&str> = filename.splitn(5, ',').collect();
        if parts.len() < 5 {
            return Ok(None);
        }

        let title = parts[3].trim();
        let translator = parts[4].trim();

        // Map to BookId
        let Some(book_id) = title_to_book_id(title) else {
            tracing::debug!("Unknown Nag Hammadi text: {}", title);
            return Ok(None);
        };

        let content = std::fs::read_to_string(path)?;
        let book = self.parse_content(book_id, title, translator, &content)?;

        Ok(Some(book))
    }

    fn parse_content(
        &self,
        id: BookId,
        title: &str,
        translator: &str,
        content: &str,
    ) -> Result<Book> {
        let mut book = Book::new(id, title);
        book.source = Some(format!("Nag Hammadi (trans. {})", translator));

        // Check if the text has numbered sayings (like Gospel of Thomas)
        let has_numbered_sayings = content.lines().any(|line| {
            let trimmed = line.trim();
            // Look for lines starting with "1. " or similar
            trimmed
                .split('.')
                .next()
                .map(|n| n.trim().parse::<u16>().is_ok())
                .unwrap_or(false)
        });

        if has_numbered_sayings {
            self.parse_numbered_text(&mut book, content);
        } else {
            self.parse_prose_text(&mut book, content);
        }

        Ok(book)
    }

    /// Parse text with numbered sayings (e.g., Gospel of Thomas)
    fn parse_numbered_text(&self, book: &mut Book, content: &str) {
        let mut chapter = Chapter::new(1);
        let mut current_saying: Option<(u16, String)> = None;

        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                // Blank line - might separate sayings, or might be within a saying
                if let Some((_, ref mut text)) = current_saying {
                    text.push(' ');
                }
                continue;
            }

            // Check if this line starts a new numbered saying
            if let Some((num, rest)) = parse_saying_number(trimmed) {
                // Save previous saying
                if let Some((saying_num, text)) = current_saying.take() {
                    let verse = self.text_to_verse(book.id, 1, saying_num, &text);
                    chapter.verses.push(verse);
                }
                current_saying = Some((num, rest.to_string()));
            } else if let Some((_, ref mut text)) = current_saying {
                // Continue current saying
                if !text.is_empty() && !text.ends_with(' ') {
                    text.push(' ');
                }
                text.push_str(trimmed);
            } else {
                // Preamble text before first saying - treat as saying 0
                current_saying = Some((0, trimmed.to_string()));
            }
        }

        // Save last saying
        if let Some((saying_num, text)) = current_saying {
            let verse = self.text_to_verse(book.id, 1, saying_num, &text);
            chapter.verses.push(verse);
        }

        if !chapter.verses.is_empty() {
            book.chapters.push(chapter);
        }
    }

    /// Parse prose text into paragraphs
    fn parse_prose_text(&self, book: &mut Book, content: &str) {
        let mut chapter = Chapter::new(1);
        let mut paragraph = String::new();
        let mut verse_num: u16 = 1;

        for line in content.lines() {
            let trimmed = line.trim();

            if trimmed.is_empty() {
                // Blank line = end of paragraph
                if !paragraph.is_empty() {
                    let verse = self.text_to_verse(book.id, 1, verse_num, &paragraph);
                    chapter.verses.push(verse);
                    verse_num += 1;
                    paragraph.clear();
                }
            } else {
                if !paragraph.is_empty() {
                    paragraph.push(' ');
                }
                paragraph.push_str(trimmed);
            }
        }

        // Final paragraph
        if !paragraph.is_empty() {
            let verse = self.text_to_verse(book.id, 1, verse_num, &paragraph);
            chapter.verses.push(verse);
        }

        if !chapter.verses.is_empty() {
            book.chapters.push(chapter);
        }
    }

    fn text_to_verse(&self, book_id: BookId, chapter: u16, verse: u16, text: &str) -> Verse {
        let words: Vec<Word> = text
            .split_whitespace()
            .map(|w| Word::new(w.to_string()))
            .collect();

        Verse::new(Reference::new(book_id, chapter, verse), words)
    }
}

impl Default for NagHammadiParser {
    fn default() -> Self {
        Self::new()
    }
}

impl Parser for NagHammadiParser {
    fn parse_file(&self, path: &Path) -> Result<Book> {
        self.parse_nh_file(path)?
            .ok_or_else(|| ParseError::InvalidFormat("Not a valid Nag Hammadi file".to_string()))
    }

    fn parse_directory(&self, path: &Path) -> Result<Vec<Book>> {
        // Handle both direct path to "data/Nag Hammadi" and parent path
        let nh_dir = if path.ends_with("Nag Hammadi") {
            path.to_path_buf()
        } else {
            let nested = path.join("data/Nag Hammadi");
            if nested.exists() {
                nested
            } else {
                path.to_path_buf()
            }
        };

        if !nh_dir.exists() {
            tracing::debug!("Nag Hammadi directory not found: {:?}", nh_dir);
            return Ok(Vec::new());
        }

        let mut books = Vec::new();
        let entries = std::fs::read_dir(&nh_dir)?;

        for entry in entries.flatten() {
            let entry_path = entry.path();
            if entry_path.is_file() {
                match self.parse_nh_file(&entry_path) {
                    Ok(Some(book)) => books.push(book),
                    Ok(None) => {}
                    Err(e) => tracing::debug!("Failed to parse {:?}: {}", entry_path, e),
                }
            }
        }

        // Sort by book ID order
        books.sort_by_key(|b| nh_book_order(&b.id));

        tracing::info!("Loaded {} Nag Hammadi texts", books.len());
        Ok(books)
    }
}

/// Parse a line that might start with a saying number, e.g. "1. And he said..."
fn parse_saying_number(line: &str) -> Option<(u16, &str)> {
    // Find the first period
    let period_pos = line.find('.')?;

    // Check if everything before the period is digits
    let num_str = &line[..period_pos];
    if num_str.is_empty() || !num_str.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }

    let num: u16 = num_str.parse().ok()?;

    // Get the rest after the period, trimmed
    let rest = line[period_pos + 1..].trim_start();

    Some((num, rest))
}

/// Map text title to BookId
fn title_to_book_id(title: &str) -> Option<BookId> {
    match title {
        "The Prayer of the Apostle Paul" => Some(BookId::PrayerOfApostlePaul),
        "The Apocryphon of James" => Some(BookId::ApocryphonOfJames),
        "The Gospel of Truth" => Some(BookId::GospelOfTruth),
        "The Treatise on the Resurrection" => Some(BookId::TreatiseOnResurrection),
        "The Tripartite Tractate" => Some(BookId::TripartiteTractate),
        "The Apocryphon of John" => Some(BookId::ApocryphonOfJohn),
        "The Gospel of Thomas" => Some(BookId::GospelOfThomas),
        "The Gospel of Philip" => Some(BookId::GospelOfPhilip),
        "The Hypostasis of the Archons The Reality of the Rulers" => {
            Some(BookId::HypostasisOfArchons)
        }
        "On the Origin of the World" => Some(BookId::OnOriginOfWorld),
        "The Exegesis on the Soul " | "The Exegesis on the Soul" => Some(BookId::ExegesisOnSoul),
        "The Book of Thomas the Contender" => Some(BookId::BookOfThomasContender),
        "The Gospel of the Egyptians" => Some(BookId::GospelOfEgyptians),
        "Eugnostos the Blessed" => Some(BookId::EugnostosBlessed),
        "The Sophia of Jesus Christ" => Some(BookId::SophiaOfJesusChrist),
        "The Dialogue of the Savior" => Some(BookId::DialogueOfSavior),
        "The Apocalypse of Paul" => Some(BookId::ApocalypseOfPaul),
        "The (First) Apocalypse of James" => Some(BookId::FirstApocalypseOfJames),
        "The (Second) Apocalypse of James" => Some(BookId::SecondApocalypseOfJames),
        "The Apocalypse of Adam" => Some(BookId::ApocalypseOfAdam),
        "The Acts of Peter and the Twelve Apostles" => Some(BookId::ActsOfPeterTwelveApostles),
        "The Thunder, Perfect Mind" | "Thunder, Perfect Mind" => Some(BookId::ThunderPerfectMind),
        "Authoritative Teaching" => Some(BookId::AuthoritativeTeaching),
        "The Concept of Our Great Power" => Some(BookId::ConceptOfGreatPower),
        "The Discourse on the Eighth and Ninth" => Some(BookId::DiscourseOnEighthNinth),
        "The Prayer of Thanksgiving" => Some(BookId::PrayerOfThanksgiving),
        "Asclepius 21-29" | "Asclepius" => Some(BookId::AsclepiusExcerpt),
        "The Paraphrase of Shem" => Some(BookId::ParaphraseOfShem),
        "The Second Treatise of the Great Seth" => Some(BookId::SecondTreatiseGreatSeth),
        "The Apocalypse of Peter" => Some(BookId::ApocalypseOfPeter),
        "The Teachings of Silvanus" => Some(BookId::TeachingsOfSilvanus),
        "The Three Steles of Seth" => Some(BookId::ThreeStelesSeth),
        "Zostrianos" => Some(BookId::Zostrianos),
        "The Letter of Peter to Philip" => Some(BookId::LetterOfPeterToPhilip),
        "Melchizedek" => Some(BookId::Melchizedek),
        "The Thought of Norea" => Some(BookId::ThoughtOfNorea),
        "The Testimony of Truth" => Some(BookId::TestimonyOfTruth),
        "Marsanes" => Some(BookId::Marsanes),
        "The Interpretation of Knowledge" => Some(BookId::InterpretationOfKnowledge),
        "A Valentinian Exposition" => Some(BookId::ValentinianExposition),
        "On the Anointing, On Baptism (A and B) and On the Eucharist (A and B)" => {
            Some(BookId::ValentinianExposition) // Part of Valentinian Exposition
        }
        "Allogenes" => Some(BookId::Allogenes),
        "Hypsiphrone" => Some(BookId::Hypsiphrone),
        "The Sentences of Sextus" => Some(BookId::SentencesOfSextus),
        "Trimorphic Protennoia" => Some(BookId::TrimorphicProtennoia),
        "The Gospel According to Mary Magdalene" => Some(BookId::GospelOfMary),
        _ => None,
    }
}

/// Order for displaying Nag Hammadi texts (by codex)
fn nh_book_order(id: &BookId) -> u8 {
    match id {
        // Codex I
        BookId::PrayerOfApostlePaul => 1,
        BookId::ApocryphonOfJames => 2,
        BookId::GospelOfTruth => 3,
        BookId::TreatiseOnResurrection => 4,
        BookId::TripartiteTractate => 5,
        // Codex II
        BookId::ApocryphonOfJohn => 6,
        BookId::GospelOfThomas => 7,
        BookId::GospelOfPhilip => 8,
        BookId::HypostasisOfArchons => 9,
        BookId::OnOriginOfWorld => 10,
        BookId::ExegesisOnSoul => 11,
        BookId::BookOfThomasContender => 12,
        // Codex III
        BookId::GospelOfEgyptians => 13,
        BookId::EugnostosBlessed => 14,
        BookId::SophiaOfJesusChrist => 15,
        BookId::DialogueOfSavior => 16,
        // Codex V
        BookId::ApocalypseOfPaul => 17,
        BookId::FirstApocalypseOfJames => 18,
        BookId::SecondApocalypseOfJames => 19,
        BookId::ApocalypseOfAdam => 20,
        // Codex VI
        BookId::ActsOfPeterTwelveApostles => 21,
        BookId::ThunderPerfectMind => 22,
        BookId::AuthoritativeTeaching => 23,
        BookId::ConceptOfGreatPower => 24,
        BookId::DiscourseOnEighthNinth => 25,
        BookId::PrayerOfThanksgiving => 26,
        BookId::AsclepiusExcerpt => 27,
        // Codex VII
        BookId::ParaphraseOfShem => 28,
        BookId::SecondTreatiseGreatSeth => 29,
        BookId::ApocalypseOfPeter => 30,
        BookId::TeachingsOfSilvanus => 31,
        BookId::ThreeStelesSeth => 32,
        // Codex VIII
        BookId::Zostrianos => 33,
        BookId::LetterOfPeterToPhilip => 34,
        // Codex IX
        BookId::Melchizedek => 35,
        BookId::ThoughtOfNorea => 36,
        BookId::TestimonyOfTruth => 37,
        // Codex X
        BookId::Marsanes => 38,
        // Codex XI
        BookId::InterpretationOfKnowledge => 39,
        BookId::ValentinianExposition => 40,
        BookId::Allogenes => 41,
        BookId::Hypsiphrone => 42,
        // Codex XII
        BookId::SentencesOfSextus => 43,
        // Codex XIII
        BookId::TrimorphicProtennoia => 44,
        // Non-NH Gnostic
        BookId::GospelOfMary => 50,
        BookId::PistisSOphia => 51,
        _ => 100,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_saying_number() {
        let (num, rest) = parse_saying_number("1. And he said...").unwrap();
        assert_eq!(num, 1);
        assert_eq!(rest, "And he said...");

        let (num, rest) = parse_saying_number("114. Simon Peter said...").unwrap();
        assert_eq!(num, 114);
        assert!(rest.starts_with("Simon"));

        // Lines without numbers should return None
        assert!(parse_saying_number("Not a saying").is_none());
        // Lines with periods but no leading number
        assert!(parse_saying_number("Jesus said. Something").is_none());
    }

    #[test]
    fn test_title_mapping() {
        assert_eq!(
            title_to_book_id("The Gospel of Thomas"),
            Some(BookId::GospelOfThomas)
        );
        assert_eq!(
            title_to_book_id("The Gospel of Truth"),
            Some(BookId::GospelOfTruth)
        );
        assert!(title_to_book_id("Unknown Text").is_none());
    }
}
