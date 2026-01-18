use std::collections::HashMap;
use std::path::Path;

use serde::Deserialize;

use super::book_mappings::{book_name_to_id, nh_title_to_book_id};
use super::Result;
use crate::model::BookId;

/// Full key including version: (version, book, chapter, verse)
pub type FullTranslationKey = (String, BookId, u16, u16);

/// Translation index mapping verse positions to text across multiple versions
#[derive(Default)]
pub struct TranslationIndex {
    /// All translations: (version_name, book, chapter, verse) -> text
    translations: HashMap<FullTranslationKey, String>,
    /// Which versions are available for each book
    versions_by_book: HashMap<BookId, Vec<String>>,
    /// All known version names
    all_versions: Vec<String>,
}

impl TranslationIndex {
    pub fn new() -> Self {
        Self::default()
    }

    /// Load translations from the library directory
    pub fn load(lib_dir: &Path) -> Self {
        let mut index = Self::new();

        // Load KJV
        let kjv_dir = lib_dir.join("kjv");
        if kjv_dir.exists() {
            if let Ok(count) = index.load_bible_translation(&kjv_dir, "kjv") {
                tracing::info!("Loaded {} KJV verses", count);
            }
        }

        // Load WEB
        let web_dir = lib_dir.join("web");
        if web_dir.exists() {
            if let Ok(count) = index.load_bible_translation(&web_dir, "web") {
                tracing::info!("Loaded {} WEB verses", count);
            }
        }

        // Load Nag Hammadi translations
        let nh_dir = lib_dir.join("nag-hammadi/data/Nag Hammadi");
        if nh_dir.exists() {
            if let Ok(count) = index.load_nag_hammadi_translations(&nh_dir) {
                tracing::info!("Loaded {} Nag Hammadi translation variants", count);
            }
        }

        index
    }

    /// Load a Bible translation (KJV/WEB style JSON)
    fn load_bible_translation(&mut self, dir: &Path, version: &str) -> Result<usize> {
        let mut count = 0;
        let entries = std::fs::read_dir(dir)?;

        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().map(|e| e == "json").unwrap_or(false) {
                if path.file_name().map(|n| n == "Books.json").unwrap_or(false) {
                    continue;
                }

                if let Ok(n) = self.load_bible_json_file(&path, version) {
                    count += n;
                }
            }
        }

        if count > 0 && !self.all_versions.contains(&version.to_string()) {
            self.all_versions.push(version.to_string());
        }

        Ok(count)
    }

    fn load_bible_json_file(&mut self, path: &Path, version: &str) -> Result<usize> {
        let content = std::fs::read_to_string(path)?;
        let book_json: BookJson = serde_json::from_str(&content)
            .map_err(|e| super::ParseError::InvalidFormat(e.to_string()))?;

        let Some(book_id) = book_name_to_id(&book_json.book, version) else {
            return Ok(0);
        };

        let mut count = 0;
        for chapter in book_json.chapters {
            let chapter_num: u16 = chapter.chapter.parse().unwrap_or(0);
            if chapter_num == 0 {
                continue;
            }

            for verse in chapter.verses {
                let verse_num: u16 = verse.verse.parse().unwrap_or(0);
                if verse_num == 0 {
                    continue;
                }

                self.insert(version, book_id, chapter_num, verse_num, verse.text);
                count += 1;
            }
        }

        Ok(count)
    }

    /// Load Nag Hammadi translations from plain text files
    fn load_nag_hammadi_translations(&mut self, dir: &Path) -> Result<usize> {
        let mut count = 0;
        let entries = std::fs::read_dir(dir)?;

        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                if let Ok(n) = self.load_nh_file(&path) {
                    count += n;
                }
            }
        }

        Ok(count)
    }

    fn load_nh_file(&mut self, path: &Path) -> Result<usize> {
        let filename = path
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| super::ParseError::InvalidFormat("invalid filename".into()))?;

        // Parse filename: "009,NH,StThomas,The Gospel of Thomas,Stephen Patterson and Marvin Meyer"
        let parts: Vec<&str> = filename.splitn(5, ',').collect();
        if parts.len() < 5 {
            return Ok(0);
        }

        let title = parts[3].trim();
        let translator = parts[4].trim();

        let Some(book_id) = nh_title_to_book_id(title) else {
            return Ok(0);
        };

        // Create a version name from the translator
        let version = translator_to_version_name(translator);

        let content = std::fs::read_to_string(path)?;
        let verses = parse_nh_content(&content);

        let mut count = 0;
        for (verse_num, text) in verses {
            self.insert(&version, book_id, 1, verse_num, text);
            count += 1;
        }

        Ok(count)
    }

    /// Insert a translation
    pub fn insert(&mut self, version: &str, book: BookId, chapter: u16, verse: u16, text: String) {
        let key = (version.to_string(), book, chapter, verse);
        self.translations.insert(key, text);

        // Track versions per book
        let versions = self.versions_by_book.entry(book).or_default();
        if !versions.contains(&version.to_string()) {
            versions.push(version.to_string());
        }

        // Track all versions
        if !self.all_versions.contains(&version.to_string()) {
            self.all_versions.push(version.to_string());
        }
    }

    /// Get the translation for a verse
    pub fn get(&self, version: &str, book: BookId, chapter: u16, verse: u16) -> Option<&str> {
        let key = (version.to_string(), book, chapter, verse);
        self.translations.get(&key).map(|s| s.as_str())
    }

    /// Get available versions for a specific book
    pub fn versions_for_book(&self, book: BookId) -> &[String] {
        self.versions_by_book
            .get(&book)
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }

    /// Get all known version names
    pub fn all_versions(&self) -> &[String] {
        &self.all_versions
    }

    /// Check if a version exists for a book
    pub fn has_version(&self, version: &str, book: BookId) -> bool {
        self.versions_by_book
            .get(&book)
            .map(|v| v.iter().any(|s| s == version))
            .unwrap_or(false)
    }

    /// Get the next version for a book (for cycling with yov)
    pub fn next_version(&self, current: &str, book: BookId) -> Option<&str> {
        let versions = self.versions_for_book(book);
        if versions.is_empty() {
            return None;
        }

        let current_idx = versions.iter().position(|v| v == current);
        let next_idx = match current_idx {
            Some(idx) => (idx + 1) % versions.len(),
            None => 0,
        };

        versions.get(next_idx).map(|s| s.as_str())
    }

    /// Get the default version for a book
    pub fn default_version(&self, book: BookId) -> Option<&str> {
        // Prefer KJV for biblical texts, first available for others
        let versions = self.versions_for_book(book);
        if versions.contains(&"kjv".to_string()) {
            Some("kjv")
        } else {
            versions.first().map(|s| s.as_str())
        }
    }

    pub fn is_empty(&self) -> bool {
        self.translations.is_empty()
    }

    pub fn len(&self) -> usize {
        self.translations.len()
    }
}

// JSON structures for Bible translations
#[derive(Deserialize)]
struct BookJson {
    book: String,
    chapters: Vec<ChapterJson>,
}

#[derive(Deserialize)]
struct ChapterJson {
    chapter: String,
    verses: Vec<VerseJson>,
}

#[derive(Deserialize)]
struct VerseJson {
    verse: String,
    text: String,
}

/// Convert translator name to a short version identifier
fn translator_to_version_name(translator: &str) -> String {
    // Create a short, readable version name
    let normalized = translator
        .to_lowercase()
        .replace(" and ", "-")
        .replace(". ", "-")
        .replace('.', "")
        .replace(' ', "-");

    // Shorten common patterns
    normalized
        .replace("stephen-", "s-")
        .replace("marvin-", "m-")
        .replace("thomas-o-", "t-")
        .replace("james-m-", "j-")
        .replace("harold-w-", "h-")
        .replace("george-w-", "g-")
        .replace("wesley-w-", "w-")
        .replace("douglas-m-", "d-")
        .replace("malcolm-l-", "m-")
        .replace("frederik-", "f-")
        .replace("bentley-", "b-")
        .replace("william-c-", "w-")
        .replace("robinson", "rob")
        .replace("patterson", "pat")
        .replace("meyer", "mey")
        .replace("lambdin", "lam")
        .replace("attridge", "att")
        .replace("macrae", "mac")
        .replace("isenberg", "isen")
        .replace("layton", "lay")
        .replace("parrott", "par")
        .replace("wisse", "wis")
}

/// Parse Nag Hammadi plain text content into verses
fn parse_nh_content(content: &str) -> Vec<(u16, String)> {
    let mut verses = Vec::new();

    // Check if text has numbered sayings
    let has_numbers = content.lines().any(|line| {
        let trimmed = line.trim();
        if let Some(pos) = trimmed.find('.') {
            trimmed[..pos].chars().all(|c| c.is_ascii_digit()) && pos > 0
        } else {
            false
        }
    });

    if has_numbers {
        // Parse numbered sayings
        let mut current_num: u16 = 0;
        let mut current_text = String::new();

        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                if !current_text.is_empty() {
                    current_text.push(' ');
                }
                continue;
            }

            // Check for new numbered saying
            if let Some(pos) = trimmed.find('.') {
                if let Ok(num) = trimmed[..pos].parse::<u16>() {
                    // Save previous saying
                    if current_num > 0 && !current_text.is_empty() {
                        verses.push((current_num, current_text.trim().to_string()));
                    }
                    current_num = num;
                    current_text = trimmed[pos + 1..].trim().to_string();
                    continue;
                }
            }

            // Continue current saying
            if !current_text.is_empty() {
                current_text.push(' ');
            }
            current_text.push_str(trimmed);
        }

        // Save last saying
        if current_num > 0 && !current_text.is_empty() {
            verses.push((current_num, current_text.trim().to_string()));
        }

        // Handle preamble (before saying 1)
        if let Some(first_num_line) = content.lines().find(|l| {
            let t = l.trim();
            t.find('.')
                .map(|p| t[..p].parse::<u16>().is_ok())
                .unwrap_or(false)
        }) {
            let preamble: String = content
                .lines()
                .take_while(|l| *l != first_num_line)
                .filter(|l| !l.trim().is_empty())
                .collect::<Vec<_>>()
                .join(" ");

            if !preamble.is_empty() {
                verses.insert(0, (0, preamble));
            }
        }
    } else {
        // Parse as paragraphs
        let mut paragraph = String::new();
        let mut verse_num: u16 = 1;

        for line in content.lines() {
            let trimmed = line.trim();

            if trimmed.is_empty() {
                if !paragraph.is_empty() {
                    verses.push((verse_num, paragraph.trim().to_string()));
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

        if !paragraph.is_empty() {
            verses.push((verse_num, paragraph.trim().to_string()));
        }
    }

    verses
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_translator_to_version() {
        let v = translator_to_version_name("Stephen Patterson and Marvin Meyer");
        assert!(v.contains("pat") && v.contains("mey"));

        let v = translator_to_version_name("Thomas O. Lambdin");
        assert!(v.contains("lam"));
    }

    #[test]
    fn test_parse_numbered_content() {
        let content = "Preamble text.\n\n1. First saying.\n\n2. Second saying.";
        let verses = parse_nh_content(content);

        assert!(verses.iter().any(|(n, _)| *n == 0)); // preamble
        assert!(verses.iter().any(|(n, t)| *n == 1 && t.contains("First")));
        assert!(verses.iter().any(|(n, t)| *n == 2 && t.contains("Second")));
    }
}
