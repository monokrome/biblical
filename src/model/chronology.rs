use super::Reference;
use serde::{Deserialize, Serialize};

/// A chronological event in biblical history
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    /// Unique identifier
    pub id: String,
    /// Event title/name
    pub title: String,
    /// Year (negative = BC, positive = AD)
    pub year: Option<i32>,
    /// Duration (e.g., "7D" for 7 days, "40Y" for 40 years)
    pub duration: Option<String>,
    /// Scripture references
    pub verses: Vec<Reference>,
    /// Participants (person IDs or names)
    pub participants: Vec<String>,
    /// Locations involved
    pub locations: Vec<String>,
    /// Which period this belongs to
    pub period: Option<String>,
    /// Source of this data (e.g., "moseley", "user")
    pub source: String,
    /// User's personal notes/interpretation
    pub notes: Option<String>,
}

impl Event {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            year: None,
            duration: None,
            verses: Vec::new(),
            participants: Vec::new(),
            locations: Vec::new(),
            period: None,
            source: "user".to_string(),
            notes: None,
        }
    }

    pub fn with_year(mut self, year: i32) -> Self {
        self.year = Some(year);
        self
    }

    pub fn with_verses(mut self, verses: Vec<Reference>) -> Self {
        self.verses = verses;
        self
    }

    pub fn with_period(mut self, period: impl Into<String>) -> Self {
        self.period = Some(period.into());
        self
    }

    /// Format year as "X BC" or "AD X"
    pub fn formatted_year(&self) -> Option<String> {
        self.year.map(|y| {
            if y < 0 {
                format!("{} BC", -y)
            } else {
                format!("AD {}", y)
            }
        })
    }
}

/// A historical period containing events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Period {
    pub id: String,
    pub name: String,
    pub start_year: Option<i32>,
    pub end_year: Option<i32>,
    pub description: Option<String>,
}

impl Period {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            start_year: None,
            end_year: None,
            description: None,
        }
    }
}

/// Index of all chronological data
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct ChronologyIndex {
    pub events: Vec<Event>,
    pub periods: Vec<Period>,
}

impl ChronologyIndex {
    pub fn new() -> Self {
        Self::default()
    }

    /// Load from JSON file
    pub fn load(path: &std::path::Path) -> std::io::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        serde_json::from_str(&content)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    }

    /// Save to JSON file
    pub fn save(&self, path: &std::path::Path) -> std::io::Result<()> {
        let content = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        std::fs::write(path, content)
    }

    /// Get events sorted by year
    pub fn events_by_year(&self) -> Vec<&Event> {
        let mut events: Vec<_> = self.events.iter().collect();
        events.sort_by_key(|e| e.year.unwrap_or(i32::MAX));
        events
    }

    /// Get events for a specific period
    pub fn events_in_period(&self, period_id: &str) -> Vec<&Event> {
        self.events
            .iter()
            .filter(|e| e.period.as_deref() == Some(period_id))
            .collect()
    }

    /// Get events referencing a specific verse
    pub fn events_for_verse(&self, reference: &Reference) -> Vec<&Event> {
        self.events
            .iter()
            .filter(|e| {
                e.verses.iter().any(|r| {
                    r.book == reference.book
                        && r.chapter == reference.chapter
                        && r.verse == reference.verse
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_formatting() {
        let event = Event::new("creation", "Creation").with_year(-4004);
        assert_eq!(event.formatted_year(), Some("4004 BC".to_string()));

        let event = Event::new("pentecost", "Pentecost").with_year(33);
        assert_eq!(event.formatted_year(), Some("AD 33".to_string()));
    }
}
