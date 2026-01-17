use serde::{Deserialize, Serialize};
use std::fmt;

/// Represents the textual tradition a work belongs to
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Tradition {
    /// Hebrew Bible, Greek NT, LXX, etc.
    #[default]
    Biblical,
    /// Nag Hammadi library, other Gnostic texts
    Gnostic,
    /// Quran, Hadith
    Islamic,
    /// Vedas, Upanishads, Mahabharata
    Vedic,
    /// Book of the Dead, Pyramid Texts
    Egyptian,
    /// Avesta
    Zoroastrian,
    /// Pali Canon, Sutras
    Buddhist,
    /// Liber AL, etc.
    Thelemic,
    /// Other traditions
    Other,
}

impl Tradition {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Biblical => "Biblical",
            Self::Gnostic => "Gnostic",
            Self::Islamic => "Islamic",
            Self::Vedic => "Vedic",
            Self::Egyptian => "Egyptian",
            Self::Zoroastrian => "Zoroastrian",
            Self::Buddhist => "Buddhist",
            Self::Thelemic => "Thelemic",
            Self::Other => "Other",
        }
    }

    /// What to call a "verse" in this tradition
    pub fn segment_name(&self) -> &'static str {
        match self {
            Self::Biblical => "Verse",
            Self::Gnostic => "Saying",
            Self::Islamic => "Ayah",
            Self::Vedic => "Mantra",
            Self::Egyptian => "Spell",
            _ => "Verse",
        }
    }

    /// What to call a "chapter" in this tradition
    pub fn division_name(&self) -> &'static str {
        match self {
            Self::Biblical => "Chapter",
            Self::Gnostic => "Section",
            Self::Islamic => "Surah",
            Self::Vedic => "Hymn",
            Self::Egyptian => "Chapter",
            _ => "Chapter",
        }
    }
}

impl fmt::Display for Tradition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name())
    }
}
