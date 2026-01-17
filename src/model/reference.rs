use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BookId {
    // Torah / Pentateuch
    Genesis,
    Exodus,
    Leviticus,
    Numbers,
    Deuteronomy,

    // Former Prophets
    Joshua,
    Judges,
    Ruth,
    Samuel1,
    Samuel2,
    Kings1,
    Kings2,

    // Latter Prophets
    Isaiah,
    Jeremiah,
    Ezekiel,

    // Twelve Minor Prophets
    Hosea,
    Joel,
    Amos,
    Obadiah,
    Jonah,
    Micah,
    Nahum,
    Habakkuk,
    Zephaniah,
    Haggai,
    Zechariah,
    Malachi,

    // Writings (Ketuvim)
    Psalms,
    Proverbs,
    Job,
    SongOfSolomon,
    Lamentations,
    Ecclesiastes,
    Esther,
    Daniel,
    Ezra,
    Nehemiah,
    Chronicles1,
    Chronicles2,

    // New Testament - Gospels
    Matthew,
    Mark,
    Luke,
    John,

    // Acts
    Acts,

    // Pauline Epistles
    Romans,
    Corinthians1,
    Corinthians2,
    Galatians,
    Ephesians,
    Philippians,
    Colossians,
    Thessalonians1,
    Thessalonians2,
    Timothy1,
    Timothy2,
    Titus,
    Philemon,

    // General Epistles
    Hebrews,
    James,
    Peter1,
    Peter2,
    John1,
    John2,
    John3,
    Jude,

    // Apocalypse
    Revelation,

    // Deuterocanonical / Apocrypha
    Tobit,
    Judith,
    AdditionsToEsther,
    WisdomOfSolomon,
    Sirach,
    Baruch,
    LetterOfJeremiah,
    PrayerOfAzariah,
    Susanna,
    BelAndTheDragon,
    Maccabees1,
    Maccabees2,
    Maccabees3,
    Maccabees4,
    Esdras1,
    Esdras2,
    PrayerOfManasseh,
    Psalm151,

    // Nag Hammadi Library (Codex I-XIII)
    PrayerOfApostlePaul,
    ApocryphonOfJames,
    GospelOfTruth,
    TreatiseOnResurrection,
    TripartiteTractate,
    ApocryphonOfJohn,
    GospelOfThomas,
    GospelOfPhilip,
    HypostasisOfArchons,
    OnOriginOfWorld,
    ExegesisOnSoul,
    BookOfThomasContender,
    GospelOfEgyptians,
    EugnostosBlessed,
    SophiaOfJesusChrist,
    DialogueOfSavior,
    ApocalypseOfPaul,
    FirstApocalypseOfJames,
    SecondApocalypseOfJames,
    ApocalypseOfAdam,
    ActsOfPeterTwelveApostles,
    ThunderPerfectMind,
    AuthoritativeTeaching,
    ConceptOfGreatPower,
    DiscourseOnEighthNinth,
    PrayerOfThanksgiving,
    AsclepiusExcerpt,
    ParaphraseOfShem,
    SecondTreatiseGreatSeth,
    ApocalypseOfPeter,
    TeachingsOfSilvanus,
    ThreeStelesSeth,
    Zostrianos,
    LetterOfPeterToPhilip,
    Melchizedek,
    ThoughtOfNorea,
    TestimonyOfTruth,
    Marsanes,
    InterpretationOfKnowledge,
    ValentinianExposition,
    Allogenes,
    Hypsiphrone,
    SentencesOfSextus,
    TrimorphicProtennoia,

    // Other Gnostic (not Nag Hammadi)
    GospelOfMary,
    PistisSOphia,
}

impl BookId {
    pub fn abbreviation(&self) -> &'static str {
        match self {
            Self::Genesis => "Gen",
            Self::Exodus => "Exod",
            Self::Leviticus => "Lev",
            Self::Numbers => "Num",
            Self::Deuteronomy => "Deut",
            Self::Joshua => "Josh",
            Self::Judges => "Judg",
            Self::Ruth => "Ruth",
            Self::Samuel1 => "1Sam",
            Self::Samuel2 => "2Sam",
            Self::Kings1 => "1Kgs",
            Self::Kings2 => "2Kgs",
            Self::Isaiah => "Isa",
            Self::Jeremiah => "Jer",
            Self::Ezekiel => "Ezek",
            Self::Hosea => "Hos",
            Self::Joel => "Joel",
            Self::Amos => "Amos",
            Self::Obadiah => "Obad",
            Self::Jonah => "Jonah",
            Self::Micah => "Mic",
            Self::Nahum => "Nah",
            Self::Habakkuk => "Hab",
            Self::Zephaniah => "Zeph",
            Self::Haggai => "Hag",
            Self::Zechariah => "Zech",
            Self::Malachi => "Mal",
            Self::Psalms => "Ps",
            Self::Proverbs => "Prov",
            Self::Job => "Job",
            Self::SongOfSolomon => "Song",
            Self::Lamentations => "Lam",
            Self::Ecclesiastes => "Eccl",
            Self::Esther => "Esth",
            Self::Daniel => "Dan",
            Self::Ezra => "Ezra",
            Self::Nehemiah => "Neh",
            Self::Chronicles1 => "1Chr",
            Self::Chronicles2 => "2Chr",
            Self::Matthew => "Matt",
            Self::Mark => "Mark",
            Self::Luke => "Luke",
            Self::John => "John",
            Self::Acts => "Acts",
            Self::Romans => "Rom",
            Self::Corinthians1 => "1Cor",
            Self::Corinthians2 => "2Cor",
            Self::Galatians => "Gal",
            Self::Ephesians => "Eph",
            Self::Philippians => "Phil",
            Self::Colossians => "Col",
            Self::Thessalonians1 => "1Thess",
            Self::Thessalonians2 => "2Thess",
            Self::Timothy1 => "1Tim",
            Self::Timothy2 => "2Tim",
            Self::Titus => "Titus",
            Self::Philemon => "Phlm",
            Self::Hebrews => "Heb",
            Self::James => "Jas",
            Self::Peter1 => "1Pet",
            Self::Peter2 => "2Pet",
            Self::John1 => "1John",
            Self::John2 => "2John",
            Self::John3 => "3John",
            Self::Jude => "Jude",
            Self::Revelation => "Rev",
            Self::Tobit => "Tob",
            Self::Judith => "Jdt",
            Self::AdditionsToEsther => "AddEsth",
            Self::WisdomOfSolomon => "Wis",
            Self::Sirach => "Sir",
            Self::Baruch => "Bar",
            Self::LetterOfJeremiah => "EpJer",
            Self::PrayerOfAzariah => "PrAzar",
            Self::Susanna => "Sus",
            Self::BelAndTheDragon => "Bel",
            Self::Maccabees1 => "1Macc",
            Self::Maccabees2 => "2Macc",
            Self::Maccabees3 => "3Macc",
            Self::Maccabees4 => "4Macc",
            Self::Esdras1 => "1Esd",
            Self::Esdras2 => "2Esd",
            Self::PrayerOfManasseh => "PrMan",
            Self::Psalm151 => "Ps151",

            // Nag Hammadi
            Self::PrayerOfApostlePaul => "PrPaul",
            Self::ApocryphonOfJames => "ApJas",
            Self::GospelOfTruth => "GTruth",
            Self::TreatiseOnResurrection => "TrRes",
            Self::TripartiteTractate => "TriTrac",
            Self::ApocryphonOfJohn => "ApJohn",
            Self::GospelOfThomas => "GThom",
            Self::GospelOfPhilip => "GPhil",
            Self::HypostasisOfArchons => "HypArch",
            Self::OnOriginOfWorld => "OrigWld",
            Self::ExegesisOnSoul => "ExSoul",
            Self::BookOfThomasContender => "BkThom",
            Self::GospelOfEgyptians => "GEgypt",
            Self::EugnostosBlessed => "Eug",
            Self::SophiaOfJesusChrist => "SJC",
            Self::DialogueOfSavior => "DialSav",
            Self::ApocalypseOfPaul => "ApPaul",
            Self::FirstApocalypseOfJames => "1ApJas",
            Self::SecondApocalypseOfJames => "2ApJas",
            Self::ApocalypseOfAdam => "ApAdam",
            Self::ActsOfPeterTwelveApostles => "ActPet12",
            Self::ThunderPerfectMind => "Thund",
            Self::AuthoritativeTeaching => "AuthT",
            Self::ConceptOfGreatPower => "ConcGP",
            Self::DiscourseOnEighthNinth => "Disc89",
            Self::PrayerOfThanksgiving => "PrThank",
            Self::AsclepiusExcerpt => "Ascl",
            Self::ParaphraseOfShem => "ParShem",
            Self::SecondTreatiseGreatSeth => "TrGSeth",
            Self::ApocalypseOfPeter => "ApPet",
            Self::TeachingsOfSilvanus => "Silv",
            Self::ThreeStelesSeth => "3StSeth",
            Self::Zostrianos => "Zost",
            Self::LetterOfPeterToPhilip => "EpPetPh",
            Self::Melchizedek => "Melch",
            Self::ThoughtOfNorea => "Norea",
            Self::TestimonyOfTruth => "TestTr",
            Self::Marsanes => "Mars",
            Self::InterpretationOfKnowledge => "IntKn",
            Self::ValentinianExposition => "ValExp",
            Self::Allogenes => "Allog",
            Self::Hypsiphrone => "Hyps",
            Self::SentencesOfSextus => "Sext",
            Self::TrimorphicProtennoia => "TriProt",

            // Other Gnostic
            Self::GospelOfMary => "GMary",
            Self::PistisSOphia => "PistSoph",
        }
    }

    pub fn is_old_testament(&self) -> bool {
        matches!(
            self,
            Self::Genesis
                | Self::Exodus
                | Self::Leviticus
                | Self::Numbers
                | Self::Deuteronomy
                | Self::Joshua
                | Self::Judges
                | Self::Ruth
                | Self::Samuel1
                | Self::Samuel2
                | Self::Kings1
                | Self::Kings2
                | Self::Isaiah
                | Self::Jeremiah
                | Self::Ezekiel
                | Self::Hosea
                | Self::Joel
                | Self::Amos
                | Self::Obadiah
                | Self::Jonah
                | Self::Micah
                | Self::Nahum
                | Self::Habakkuk
                | Self::Zephaniah
                | Self::Haggai
                | Self::Zechariah
                | Self::Malachi
                | Self::Psalms
                | Self::Proverbs
                | Self::Job
                | Self::SongOfSolomon
                | Self::Lamentations
                | Self::Ecclesiastes
                | Self::Esther
                | Self::Daniel
                | Self::Ezra
                | Self::Nehemiah
                | Self::Chronicles1
                | Self::Chronicles2
        )
    }

    pub fn is_new_testament(&self) -> bool {
        matches!(
            self,
            Self::Matthew
                | Self::Mark
                | Self::Luke
                | Self::John
                | Self::Acts
                | Self::Romans
                | Self::Corinthians1
                | Self::Corinthians2
                | Self::Galatians
                | Self::Ephesians
                | Self::Philippians
                | Self::Colossians
                | Self::Thessalonians1
                | Self::Thessalonians2
                | Self::Timothy1
                | Self::Timothy2
                | Self::Titus
                | Self::Philemon
                | Self::Hebrews
                | Self::James
                | Self::Peter1
                | Self::Peter2
                | Self::John1
                | Self::John2
                | Self::John3
                | Self::Jude
                | Self::Revelation
        )
    }

    pub fn is_deuterocanonical(&self) -> bool {
        matches!(
            self,
            Self::Tobit
                | Self::Judith
                | Self::AdditionsToEsther
                | Self::WisdomOfSolomon
                | Self::Sirach
                | Self::Baruch
                | Self::LetterOfJeremiah
                | Self::PrayerOfAzariah
                | Self::Susanna
                | Self::BelAndTheDragon
                | Self::Maccabees1
                | Self::Maccabees2
                | Self::Maccabees3
                | Self::Maccabees4
                | Self::Esdras1
                | Self::Esdras2
                | Self::PrayerOfManasseh
                | Self::Psalm151
        )
    }

    pub fn is_gnostic(&self) -> bool {
        matches!(
            self,
            Self::PrayerOfApostlePaul
                | Self::ApocryphonOfJames
                | Self::GospelOfTruth
                | Self::TreatiseOnResurrection
                | Self::TripartiteTractate
                | Self::ApocryphonOfJohn
                | Self::GospelOfThomas
                | Self::GospelOfPhilip
                | Self::HypostasisOfArchons
                | Self::OnOriginOfWorld
                | Self::ExegesisOnSoul
                | Self::BookOfThomasContender
                | Self::GospelOfEgyptians
                | Self::EugnostosBlessed
                | Self::SophiaOfJesusChrist
                | Self::DialogueOfSavior
                | Self::ApocalypseOfPaul
                | Self::FirstApocalypseOfJames
                | Self::SecondApocalypseOfJames
                | Self::ApocalypseOfAdam
                | Self::ActsOfPeterTwelveApostles
                | Self::ThunderPerfectMind
                | Self::AuthoritativeTeaching
                | Self::ConceptOfGreatPower
                | Self::DiscourseOnEighthNinth
                | Self::PrayerOfThanksgiving
                | Self::AsclepiusExcerpt
                | Self::ParaphraseOfShem
                | Self::SecondTreatiseGreatSeth
                | Self::ApocalypseOfPeter
                | Self::TeachingsOfSilvanus
                | Self::ThreeStelesSeth
                | Self::Zostrianos
                | Self::LetterOfPeterToPhilip
                | Self::Melchizedek
                | Self::ThoughtOfNorea
                | Self::TestimonyOfTruth
                | Self::Marsanes
                | Self::InterpretationOfKnowledge
                | Self::ValentinianExposition
                | Self::Allogenes
                | Self::Hypsiphrone
                | Self::SentencesOfSextus
                | Self::TrimorphicProtennoia
                | Self::GospelOfMary
                | Self::PistisSOphia
        )
    }

    pub fn tradition(&self) -> super::tradition::Tradition {
        if self.is_gnostic() {
            super::tradition::Tradition::Gnostic
        } else {
            super::tradition::Tradition::Biblical
        }
    }
}

impl fmt::Display for BookId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.abbreviation())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Reference {
    pub book: BookId,
    pub chapter: u16,
    pub verse: u16,
    pub word: Option<u16>,
}

impl Reference {
    pub fn new(book: BookId, chapter: u16, verse: u16) -> Self {
        Self {
            book,
            chapter,
            verse,
            word: None,
        }
    }

    pub fn with_word(book: BookId, chapter: u16, verse: u16, word: u16) -> Self {
        Self {
            book,
            chapter,
            verse,
            word: Some(word),
        }
    }
}

impl fmt::Display for Reference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.word {
            Some(w) => write!(f, "{} {}:{}:{}", self.book, self.chapter, self.verse, w),
            None => write!(f, "{} {}:{}", self.book, self.chapter, self.verse),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ReferenceParseError {
    #[error("invalid format: expected 'Book Chapter:Verse'")]
    InvalidFormat,
    #[error("unknown book: {0}")]
    UnknownBook(String),
    #[error("invalid chapter number: {0}")]
    InvalidChapter(String),
    #[error("invalid verse number: {0}")]
    InvalidVerse(String),
}

impl FromStr for Reference {
    type Err = ReferenceParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split_whitespace().collect();
        if parts.is_empty() || parts.len() > 2 {
            return Err(ReferenceParseError::InvalidFormat);
        }

        let book = parse_book_name(parts[0])?;

        // If no chapter:verse provided, default to 1:1
        if parts.len() == 1 {
            return Ok(Reference::new(book, 1, 1));
        }

        let cv: Vec<&str> = parts[1].split(':').collect();
        let chapter = cv[0]
            .parse()
            .map_err(|_| ReferenceParseError::InvalidChapter(cv[0].to_string()))?;

        // If no verse provided, default to verse 1
        let verse = if cv.len() >= 2 {
            cv[1]
                .parse()
                .map_err(|_| ReferenceParseError::InvalidVerse(cv[1].to_string()))?
        } else {
            1
        };

        Ok(Reference::new(book, chapter, verse))
    }
}

fn parse_book_name(s: &str) -> Result<BookId, ReferenceParseError> {
    let lower = s.to_lowercase();
    match lower.as_str() {
        "gen" | "genesis" => Ok(BookId::Genesis),
        "exod" | "exodus" | "ex" => Ok(BookId::Exodus),
        "lev" | "leviticus" => Ok(BookId::Leviticus),
        "num" | "numbers" => Ok(BookId::Numbers),
        "deut" | "deuteronomy" => Ok(BookId::Deuteronomy),
        "josh" | "joshua" => Ok(BookId::Joshua),
        "judg" | "judges" => Ok(BookId::Judges),
        "ruth" => Ok(BookId::Ruth),
        "1sam" | "1samuel" => Ok(BookId::Samuel1),
        "2sam" | "2samuel" => Ok(BookId::Samuel2),
        "1kgs" | "1kings" => Ok(BookId::Kings1),
        "2kgs" | "2kings" => Ok(BookId::Kings2),
        "isa" | "isaiah" => Ok(BookId::Isaiah),
        "jer" | "jeremiah" => Ok(BookId::Jeremiah),
        "ezek" | "ezekiel" => Ok(BookId::Ezekiel),
        "hos" | "hosea" => Ok(BookId::Hosea),
        "joel" => Ok(BookId::Joel),
        "amos" => Ok(BookId::Amos),
        "obad" | "obadiah" => Ok(BookId::Obadiah),
        "jonah" => Ok(BookId::Jonah),
        "mic" | "micah" => Ok(BookId::Micah),
        "nah" | "nahum" => Ok(BookId::Nahum),
        "hab" | "habakkuk" => Ok(BookId::Habakkuk),
        "zeph" | "zephaniah" => Ok(BookId::Zephaniah),
        "hag" | "haggai" => Ok(BookId::Haggai),
        "zech" | "zechariah" => Ok(BookId::Zechariah),
        "mal" | "malachi" => Ok(BookId::Malachi),
        "ps" | "psalms" | "psalm" => Ok(BookId::Psalms),
        "prov" | "proverbs" => Ok(BookId::Proverbs),
        "job" => Ok(BookId::Job),
        "song" | "songofsolomon" | "canticles" | "sos" => Ok(BookId::SongOfSolomon),
        "lam" | "lamentations" => Ok(BookId::Lamentations),
        "ecc" | "eccl" | "ecclesiastes" | "qoheleth" => Ok(BookId::Ecclesiastes),
        "esth" | "esther" => Ok(BookId::Esther),
        "dan" | "daniel" => Ok(BookId::Daniel),
        "ezra" => Ok(BookId::Ezra),
        "neh" | "nehemiah" => Ok(BookId::Nehemiah),
        "1chr" | "1chronicles" => Ok(BookId::Chronicles1),
        "2chr" | "2chronicles" => Ok(BookId::Chronicles2),
        "matt" | "matthew" => Ok(BookId::Matthew),
        "mark" => Ok(BookId::Mark),
        "luke" => Ok(BookId::Luke),
        "john" => Ok(BookId::John),
        "acts" => Ok(BookId::Acts),
        "rom" | "romans" => Ok(BookId::Romans),
        "1cor" | "1corinthians" => Ok(BookId::Corinthians1),
        "2cor" | "2corinthians" => Ok(BookId::Corinthians2),
        "gal" | "galatians" => Ok(BookId::Galatians),
        "eph" | "ephesians" => Ok(BookId::Ephesians),
        "phil" | "philippians" => Ok(BookId::Philippians),
        "col" | "colossians" => Ok(BookId::Colossians),
        "1thess" | "1thessalonians" => Ok(BookId::Thessalonians1),
        "2thess" | "2thessalonians" => Ok(BookId::Thessalonians2),
        "1tim" | "1timothy" => Ok(BookId::Timothy1),
        "2tim" | "2timothy" => Ok(BookId::Timothy2),
        "titus" => Ok(BookId::Titus),
        "phlm" | "philemon" => Ok(BookId::Philemon),
        "heb" | "hebrews" => Ok(BookId::Hebrews),
        "jas" | "james" => Ok(BookId::James),
        "1pet" | "1peter" => Ok(BookId::Peter1),
        "2pet" | "2peter" => Ok(BookId::Peter2),
        "1john" => Ok(BookId::John1),
        "2john" => Ok(BookId::John2),
        "3john" => Ok(BookId::John3),
        "jude" => Ok(BookId::Jude),
        "rev" | "revelation" | "apocalypse" => Ok(BookId::Revelation),
        _ => Err(ReferenceParseError::UnknownBook(s.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reference_display() {
        let r = Reference::new(BookId::Genesis, 1, 1);
        assert_eq!(r.to_string(), "Gen 1:1");
    }

    #[test]
    fn test_reference_parse() {
        let r: Reference = "Gen 1:1".parse().unwrap();
        assert_eq!(r.book, BookId::Genesis);
        assert_eq!(r.chapter, 1);
        assert_eq!(r.verse, 1);
    }

    #[test]
    fn test_book_categories() {
        assert!(BookId::Genesis.is_old_testament());
        assert!(!BookId::Genesis.is_new_testament());
        assert!(BookId::Matthew.is_new_testament());
        assert!(BookId::Tobit.is_deuterocanonical());
    }
}
