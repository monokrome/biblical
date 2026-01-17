use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;

use super::Result;
use crate::model::BookId;

/// Word gloss data from the BHSA interlinear corpus
#[derive(Debug, Clone)]
pub struct WordGloss {
    pub hebrew: String,
    pub gloss: String,
    pub extended_gloss: Option<String>,
    pub transliteration: Option<String>,
    pub morphology: Option<String>,
}

/// Key for looking up glosses: (book, chapter, verse, word_index)
pub type GlossKey = (BookId, u16, u16, usize);

/// Gloss index mapping verse positions to word glosses
pub struct GlossIndex {
    glosses: HashMap<GlossKey, WordGloss>,
}

impl GlossIndex {
    pub fn new() -> Self {
        Self {
            glosses: HashMap::new(),
        }
    }

    /// Load glosses from the BHSA extended features CSV
    pub fn load_from_zip(path: &Path) -> Result<Self> {
        let file = std::fs::File::open(path)?;
        let mut archive = zip::ZipArchive::new(file)
            .map_err(|e| super::ParseError::InvalidFormat(format!("zip error: {}", e)))?;

        let csv_file = archive
            .by_name("BHSA-with-extended-features.csv")
            .map_err(|e| super::ParseError::InvalidFormat(format!("zip entry error: {}", e)))?;

        Self::load_from_reader(csv_file)
    }

    /// Load glosses from a reader (CSV format)
    pub fn load_from_reader<R: Read>(reader: R) -> Result<Self> {
        let mut index = Self::new();
        let buf_reader = BufReader::new(reader);
        let mut word_counts: HashMap<(BookId, u16, u16), usize> = HashMap::new();

        for (line_num, line_result) in buf_reader.lines().enumerate() {
            if line_num == 0 {
                continue; // Skip header
            }

            let line = line_result?;
            if let Some(entry) = parse_extended_features_line(&line) {
                let key = (entry.book, entry.chapter, entry.verse);
                let word_idx = word_counts.entry(key).or_insert(0);

                let gloss_key = (entry.book, entry.chapter, entry.verse, *word_idx);
                index.glosses.insert(gloss_key, entry.gloss);

                *word_idx += 1;
            }
        }

        Ok(index)
    }

    /// Get the gloss for a word at a specific position
    pub fn get(
        &self,
        book: BookId,
        chapter: u16,
        verse: u16,
        word_index: usize,
    ) -> Option<&WordGloss> {
        self.glosses.get(&(book, chapter, verse, word_index))
    }

    /// Number of glosses loaded
    pub fn len(&self) -> usize {
        self.glosses.len()
    }

    pub fn is_empty(&self) -> bool {
        self.glosses.is_empty()
    }
}

impl Default for GlossIndex {
    fn default() -> Self {
        Self::new()
    }
}

struct ParsedEntry {
    book: BookId,
    chapter: u16,
    verse: u16,
    gloss: WordGloss,
}

fn parse_extended_features_line(line: &str) -> Option<ParsedEntry> {
    let fields: Vec<&str> = line.split('\t').collect();

    if fields.len() < 21 {
        return None;
    }

    // Parse verse reference from field 4: 〔BHSverseSort｜BHSbook｜BHSchapter｜BHSverse〕
    let verse_ref = fields.get(4)?;
    let (book, chapter, verse) = parse_bhs_verse_ref(verse_ref)?;

    // Get Hebrew text (field 9), strip HTML tags
    let hebrew_raw = fields.get(9).unwrap_or(&"");
    let hebrew = strip_html_tags(hebrew_raw);

    // Get gloss (field 19)
    let gloss = fields.get(19).unwrap_or(&"").to_string();

    // Get extended gloss (field 20)
    let extended_gloss = fields
        .get(20)
        .map(|s| s.to_string())
        .filter(|s| !s.is_empty());

    // Get transliteration (field 11)
    let transliteration = fields
        .get(11)
        .map(|s| s.to_string())
        .filter(|s| !s.is_empty());

    // Get morphology (field 18)
    let morphology = fields
        .get(18)
        .map(|s| s.to_string())
        .filter(|s| !s.is_empty());

    Some(ParsedEntry {
        book,
        chapter,
        verse,
        gloss: WordGloss {
            hebrew,
            gloss,
            extended_gloss,
            transliteration,
            morphology,
        },
    })
}

/// Parse verse reference like 〔1｜1｜1｜1〕 -> (book_num, chapter, verse)
fn parse_bhs_verse_ref(s: &str) -> Option<(BookId, u16, u16)> {
    // Remove brackets and split on ｜
    let inner = s.trim_start_matches('〔').trim_end_matches('〕');
    let parts: Vec<&str> = inner.split('｜').collect();

    if parts.len() < 4 {
        return None;
    }

    let book_num: u16 = parts.get(1)?.parse().ok()?;
    let chapter: u16 = parts.get(2)?.parse().ok()?;
    let verse: u16 = parts.get(3)?.parse().ok()?;

    let book = book_id_from_bhs_number(book_num)?;
    Some((book, chapter, verse))
}

fn book_id_from_bhs_number(n: u16) -> Option<BookId> {
    // BHS book order (Hebrew Bible order)
    match n {
        1 => Some(BookId::Genesis),
        2 => Some(BookId::Exodus),
        3 => Some(BookId::Leviticus),
        4 => Some(BookId::Numbers),
        5 => Some(BookId::Deuteronomy),
        6 => Some(BookId::Joshua),
        7 => Some(BookId::Judges),
        8 => Some(BookId::Samuel1),
        9 => Some(BookId::Samuel2),
        10 => Some(BookId::Kings1),
        11 => Some(BookId::Kings2),
        12 => Some(BookId::Isaiah),
        13 => Some(BookId::Jeremiah),
        14 => Some(BookId::Ezekiel),
        15 => Some(BookId::Hosea),
        16 => Some(BookId::Joel),
        17 => Some(BookId::Amos),
        18 => Some(BookId::Obadiah),
        19 => Some(BookId::Jonah),
        20 => Some(BookId::Micah),
        21 => Some(BookId::Nahum),
        22 => Some(BookId::Habakkuk),
        23 => Some(BookId::Zephaniah),
        24 => Some(BookId::Haggai),
        25 => Some(BookId::Zechariah),
        26 => Some(BookId::Malachi),
        27 => Some(BookId::Psalms),
        28 => Some(BookId::Proverbs),
        29 => Some(BookId::Job),
        30 => Some(BookId::SongOfSolomon),
        31 => Some(BookId::Ruth),
        32 => Some(BookId::Lamentations),
        33 => Some(BookId::Ecclesiastes),
        34 => Some(BookId::Esther),
        35 => Some(BookId::Daniel),
        36 => Some(BookId::Ezra),
        37 => Some(BookId::Nehemiah),
        38 => Some(BookId::Chronicles1),
        39 => Some(BookId::Chronicles2),
        _ => None,
    }
}

fn strip_html_tags(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    let mut in_tag = false;

    for c in s.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => result.push(c),
            _ => {}
        }
    }

    result.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_bhs_verse_ref() {
        let result = parse_bhs_verse_ref("〔1｜1｜1｜1〕");
        assert_eq!(result, Some((BookId::Genesis, 1, 1)));

        let result = parse_bhs_verse_ref("〔100｜2｜3｜4〕");
        assert_eq!(result, Some((BookId::Exodus, 3, 4)));
    }

    #[test]
    fn test_strip_html_tags() {
        assert_eq!(strip_html_tags("<heb>בְּ</heb>"), "בְּ");
        assert_eq!(strip_html_tags("<heb>רֵאשִׁ֖ית</heb><heb> </heb>"), "רֵאשִׁ֖ית");
    }
}
