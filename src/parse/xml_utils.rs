use quick_xml::events::BytesStart;

/// Extract an attribute value from an XML element by name
pub fn get_attr(event: &BytesStart, name: &[u8]) -> Option<String> {
    event
        .attributes()
        .flatten()
        .find(|attr| attr.key.as_ref() == name)
        .map(|attr| String::from_utf8_lossy(&attr.value).into_owned())
}

/// Extract an attribute value, returning empty string if not found
pub fn get_attr_or_empty(event: &BytesStart, name: &[u8]) -> String {
    get_attr(event, name).unwrap_or_default()
}

/// Extract multiple attributes at once, returning a tuple
pub fn get_attrs_2(event: &BytesStart, name1: &[u8], name2: &[u8]) -> (Option<String>, Option<String>) {
    let mut val1 = None;
    let mut val2 = None;

    for attr in event.attributes().flatten() {
        let key = attr.key.as_ref();
        if key == name1 {
            val1 = Some(String::from_utf8_lossy(&attr.value).into_owned());
        } else if key == name2 {
            val2 = Some(String::from_utf8_lossy(&attr.value).into_owned());
        }
    }

    (val1, val2)
}

/// Extract three attributes at once
pub fn get_attrs_3(
    event: &BytesStart,
    name1: &[u8],
    name2: &[u8],
    name3: &[u8],
) -> (Option<String>, Option<String>, Option<String>) {
    let mut val1 = None;
    let mut val2 = None;
    let mut val3 = None;

    for attr in event.attributes().flatten() {
        let key = attr.key.as_ref();
        if key == name1 {
            val1 = Some(String::from_utf8_lossy(&attr.value).into_owned());
        } else if key == name2 {
            val2 = Some(String::from_utf8_lossy(&attr.value).into_owned());
        } else if key == name3 {
            val3 = Some(String::from_utf8_lossy(&attr.value).into_owned());
        }
    }

    (val1, val2, val3)
}

/// Parse a reference string like "Gen.1.1" into (book_abbrev, chapter, verse)
pub fn parse_osis_ref(s: &str) -> Option<(&str, u16, u16)> {
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() >= 3 {
        let book = parts[0];
        let chapter = parts[1].parse().ok()?;
        let verse = parts[2].parse().ok()?;
        Some((book, chapter, verse))
    } else {
        None
    }
}

/// Parse a chapter:verse string like "1:1" into (chapter, verse)
pub fn parse_chapter_verse(s: &str) -> Option<(u16, u16)> {
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() == 2 {
        let chapter = parts[0].parse().ok()?;
        let verse = parts[1].parse().ok()?;
        Some((chapter, verse))
    } else {
        None
    }
}

/// Extract chapter number from OSIS ID like "Gen.1" or "Gen.1.1"
pub fn parse_chapter_from_osis_id(s: &str) -> Option<u16> {
    s.split('.').nth(1)?.parse().ok()
}

/// Extract verse number from OSIS ID like "Gen.1.1"
pub fn parse_verse_from_osis_id(s: &str) -> Option<u16> {
    s.split('.').nth(2)?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_osis_ref() {
        assert_eq!(parse_osis_ref("Gen.1.1"), Some(("Gen", 1, 1)));
        assert_eq!(parse_osis_ref("John.3.16"), Some(("John", 3, 16)));
        assert_eq!(parse_osis_ref("invalid"), None);
    }

    #[test]
    fn test_parse_chapter_verse() {
        assert_eq!(parse_chapter_verse("1:1"), Some((1, 1)));
        assert_eq!(parse_chapter_verse("3:16"), Some((3, 16)));
        assert_eq!(parse_chapter_verse("invalid"), None);
    }

    #[test]
    fn test_parse_chapter_from_osis_id() {
        assert_eq!(parse_chapter_from_osis_id("Gen.1"), Some(1));
        assert_eq!(parse_chapter_from_osis_id("Exod.12"), Some(12));
        assert_eq!(parse_chapter_from_osis_id("Gen.1.1"), Some(1));
    }

    #[test]
    fn test_parse_verse_from_osis_id() {
        assert_eq!(parse_verse_from_osis_id("Gen.1.1"), Some(1));
        assert_eq!(parse_verse_from_osis_id("Exod.12.31"), Some(31));
        assert_eq!(parse_verse_from_osis_id("Gen.1"), None);
    }
}
