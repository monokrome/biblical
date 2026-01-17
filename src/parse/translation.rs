use std::collections::HashMap;
use std::path::Path;

use serde::Deserialize;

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

/// Map book name from JSON to BookId (for Bible translations)
fn book_name_to_id(name: &str, version: &str) -> Option<BookId> {
    let normalized = name.replace(' ', "").to_lowercase();

    // Handle WEB's Hebrew names
    if version == "web" {
        match normalized.as_str() {
            "1yochanan" => return Some(BookId::John1),
            "2yochanan" => return Some(BookId::John2),
            "3yochanan" => return Some(BookId::John3),
            "yochanan" => return Some(BookId::John),
            "mattityahu" => return Some(BookId::Matthew),
            "markos" => return Some(BookId::Mark),
            "loukas" => return Some(BookId::Luke),
            "ya'akov" | "yaakov" => return Some(BookId::James),
            "kefa" | "1kefa" => return Some(BookId::Peter1),
            "2kefa" => return Some(BookId::Peter2),
            "y'hudah" | "yhudah" | "yehudah" => return Some(BookId::Jude),
            "hitgalut" => return Some(BookId::Revelation),
            _ => {}
        }
    }

    // Standard mappings
    match normalized.as_str() {
        "genesis" => Some(BookId::Genesis),
        "exodus" => Some(BookId::Exodus),
        "leviticus" => Some(BookId::Leviticus),
        "numbers" => Some(BookId::Numbers),
        "deuteronomy" => Some(BookId::Deuteronomy),
        "joshua" => Some(BookId::Joshua),
        "judges" => Some(BookId::Judges),
        "ruth" => Some(BookId::Ruth),
        "1samuel" => Some(BookId::Samuel1),
        "2samuel" => Some(BookId::Samuel2),
        "1kings" => Some(BookId::Kings1),
        "2kings" => Some(BookId::Kings2),
        "1chronicles" => Some(BookId::Chronicles1),
        "2chronicles" => Some(BookId::Chronicles2),
        "ezra" => Some(BookId::Ezra),
        "nehemiah" => Some(BookId::Nehemiah),
        "esther" => Some(BookId::Esther),
        "job" => Some(BookId::Job),
        "psalms" | "psalm" => Some(BookId::Psalms),
        "proverbs" => Some(BookId::Proverbs),
        "ecclesiastes" => Some(BookId::Ecclesiastes),
        "songofsolomon" | "songofsongs" => Some(BookId::SongOfSolomon),
        "isaiah" => Some(BookId::Isaiah),
        "jeremiah" => Some(BookId::Jeremiah),
        "lamentations" => Some(BookId::Lamentations),
        "ezekiel" => Some(BookId::Ezekiel),
        "daniel" => Some(BookId::Daniel),
        "hosea" => Some(BookId::Hosea),
        "joel" => Some(BookId::Joel),
        "amos" => Some(BookId::Amos),
        "obadiah" => Some(BookId::Obadiah),
        "jonah" => Some(BookId::Jonah),
        "micah" => Some(BookId::Micah),
        "nahum" => Some(BookId::Nahum),
        "habakkuk" => Some(BookId::Habakkuk),
        "zephaniah" => Some(BookId::Zephaniah),
        "haggai" => Some(BookId::Haggai),
        "zechariah" => Some(BookId::Zechariah),
        "malachi" => Some(BookId::Malachi),
        "matthew" => Some(BookId::Matthew),
        "mark" => Some(BookId::Mark),
        "luke" => Some(BookId::Luke),
        "john" => Some(BookId::John),
        "acts" | "actsoftheapostles" => Some(BookId::Acts),
        "romans" => Some(BookId::Romans),
        "1corinthians" => Some(BookId::Corinthians1),
        "2corinthians" => Some(BookId::Corinthians2),
        "galatians" => Some(BookId::Galatians),
        "ephesians" => Some(BookId::Ephesians),
        "philippians" => Some(BookId::Philippians),
        "colossians" => Some(BookId::Colossians),
        "1thessalonians" => Some(BookId::Thessalonians1),
        "2thessalonians" => Some(BookId::Thessalonians2),
        "1timothy" => Some(BookId::Timothy1),
        "2timothy" => Some(BookId::Timothy2),
        "titus" => Some(BookId::Titus),
        "philemon" => Some(BookId::Philemon),
        "hebrews" => Some(BookId::Hebrews),
        "james" => Some(BookId::James),
        "1peter" => Some(BookId::Peter1),
        "2peter" => Some(BookId::Peter2),
        "1john" => Some(BookId::John1),
        "2john" => Some(BookId::John2),
        "3john" => Some(BookId::John3),
        "jude" => Some(BookId::Jude),
        "revelation" | "revelations" => Some(BookId::Revelation),
        _ => None,
    }
}

/// Map NH text title to BookId
fn nh_title_to_book_id(title: &str) -> Option<BookId> {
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
            Some(BookId::ValentinianExposition)
        }
        "Allogenes" => Some(BookId::Allogenes),
        "Hypsiphrone" => Some(BookId::Hypsiphrone),
        "The Sentences of Sextus" => Some(BookId::SentencesOfSextus),
        "Trimorphic Protennoia" => Some(BookId::TrimorphicProtennoia),
        "The Gospel According to Mary Magdalene" => Some(BookId::GospelOfMary),
        _ => None,
    }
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
