mod git;

pub use git::GitSource;

use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SourceError {
    #[error("git error: {0}")]
    Git(#[from] git2::Error),
    #[error("http error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("source not found: {0}")]
    NotFound(String),
}

pub type Result<T> = std::result::Result<T, SourceError>;

pub trait Source {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn fetch(&self, dest: &Path) -> Result<()>;
    fn is_cached(&self, dest: &Path) -> bool;
}

#[derive(Debug, Clone)]
pub struct SourceInfo {
    pub name: String,
    pub description: String,
    pub url: String,
    pub license: String,
    pub format: SourceFormat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceFormat {
    OsisXml,
    Usfm,
    Csv,
    Tsv,
    Json,
    PlainText,
    Html,
    Pdf,
}

pub fn all_sources() -> Vec<SourceInfo> {
    vec![
        // Hebrew Bible - Jewish Masoretic tradition
        SourceInfo {
            name: "oshb".to_string(),
            description: "Open Scriptures Hebrew Bible (Westminster Leningrad Codex) - Jewish Masoretic tradition".to_string(),
            url: "https://github.com/openscriptures/morphhb.git".to_string(),
            license: "CC-BY 4.0 / Public Domain (base text)".to_string(),
            format: SourceFormat::OsisXml,
        },
        SourceInfo {
            name: "open-hebrew-bible".to_string(),
            description: "Open Hebrew Bible Project (ETCBC/OpenScriptures/Berean alignment)".to_string(),
            url: "https://github.com/eliranwong/OpenHebrewBible.git".to_string(),
            license: "CC-BY".to_string(),
            format: SourceFormat::Csv,
        },
        // Greek New Testament - Eastern Orthodox / Byzantine tradition
        SourceInfo {
            name: "byzantine".to_string(),
            description: "Byzantine Majority Text (Robinson-Pierpont) - Eastern Orthodox tradition".to_string(),
            url: "https://github.com/byztxt/byzantine-majority-text.git".to_string(),
            license: "Public Domain".to_string(),
            format: SourceFormat::Csv,
        },
        // Septuagint - Pre-Christian Jewish translation (public domain edition)
        SourceInfo {
            name: "lxx-swete".to_string(),
            description: "Septuagint (Swete 1909-1930) - Public domain, pre-Vatican edition".to_string(),
            url: "https://github.com/eliranwong/LXX-Swete-1930.git".to_string(),
            license: "Public Domain".to_string(),
            format: SourceFormat::Csv,
        },
        // English Translations
        SourceInfo {
            name: "kjv".to_string(),
            description: "King James Version (1769 Cambridge Edition) - Classic English translation".to_string(),
            url: "https://github.com/aruljohn/Bible-kjv.git".to_string(),
            license: "Public Domain".to_string(),
            format: SourceFormat::Json,
        },
        SourceInfo {
            name: "web".to_string(),
            description: "World English Bible - Modern English public domain translation".to_string(),
            url: "https://github.com/aruljohn/Bible-wmb.git".to_string(),
            license: "Public Domain".to_string(),
            format: SourceFormat::Json,
        },
        // Gnostic Texts
        SourceInfo {
            name: "nag-hammadi".to_string(),
            description: "Nag Hammadi Library - Gnostic texts (Gospel of Thomas, Philip, etc.)".to_string(),
            url: "https://github.com/TraxData313/Bible-vs-NagHammadi-match-score.git".to_string(),
            license: "Public Domain (translations)".to_string(),
            format: SourceFormat::PlainText,
        },
    ]
}

pub fn get_source(name: &str) -> Option<SourceInfo> {
    all_sources().into_iter().find(|s| s.name == name)
}
