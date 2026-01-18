use crate::model::BookId;

/// Map book name from JSON to BookId (for Bible translations)
pub fn book_name_to_id(name: &str, version: &str) -> Option<BookId> {
    let normalized = name.replace(' ', "").to_lowercase();

    // Handle WEB's Hebrew names
    if version == "web" {
        if let Some(id) = web_hebrew_name_to_id(&normalized) {
            return Some(id);
        }
    }

    standard_book_name_to_id(&normalized)
}

/// Map WEB translation's Hebrew names to BookId
fn web_hebrew_name_to_id(normalized: &str) -> Option<BookId> {
    match normalized {
        "1yochanan" => Some(BookId::John1),
        "2yochanan" => Some(BookId::John2),
        "3yochanan" => Some(BookId::John3),
        "yochanan" => Some(BookId::John),
        "mattityahu" => Some(BookId::Matthew),
        "markos" => Some(BookId::Mark),
        "loukas" => Some(BookId::Luke),
        "ya'akov" | "yaakov" => Some(BookId::James),
        "kefa" | "1kefa" => Some(BookId::Peter1),
        "2kefa" => Some(BookId::Peter2),
        "y'hudah" | "yhudah" | "yehudah" => Some(BookId::Jude),
        "hitgalut" => Some(BookId::Revelation),
        _ => None,
    }
}

/// Standard Bible book name mappings
fn standard_book_name_to_id(normalized: &str) -> Option<BookId> {
    match normalized {
        // Old Testament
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

        // New Testament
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

/// Map Nag Hammadi text title to BookId
pub fn nh_title_to_book_id(title: &str) -> Option<BookId> {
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
