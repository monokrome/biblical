use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PartOfSpeech {
    Noun,
    Verb,
    Adjective,
    Adverb,
    Pronoun,
    Preposition,
    Conjunction,
    Particle,
    Interjection,
    Article,
    Numeral,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Person {
    First,
    Second,
    Third,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GramNumber {
    Singular,
    Dual,
    Plural,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Gender {
    Masculine,
    Feminine,
    Neuter,
    Common,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tense {
    // Greek tenses
    Present,
    Imperfect,
    Aorist,
    Future,
    Perfect,
    Pluperfect,
    FuturePerfect,

    // Hebrew aspects
    Qatal,     // Perfect
    Yiqtol,    // Imperfect
    Wayyiqtol, // Consecutive imperfect
    Weqatal,   // Consecutive perfect
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Voice {
    Active,
    Middle,
    Passive,
    MiddlePassive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mood {
    Indicative,
    Subjunctive,
    Optative,
    Imperative,
    Infinitive,
    Participle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Case {
    Nominative,
    Genitive,
    Dative,
    Accusative,
    Vocative,
    Absolute,  // Hebrew construct/absolute state
    Construct, // Hebrew construct state
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HebrewStem {
    Qal,
    Niphal,
    Piel,
    Pual,
    Hiphil,
    Hophal,
    Hithpael,
    // Aramaic stems
    Peal,
    Pael,
    Aphel,
    Ithpeel,
    Ithpaal,
    Shaphel,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Morphology {
    pub part_of_speech: PartOfSpeech,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub person: Option<Person>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<GramNumber>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gender: Option<Gender>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tense: Option<Tense>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice: Option<Voice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mood: Option<Mood>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub case: Option<Case>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hebrew_stem: Option<HebrewStem>,
}

impl Morphology {
    pub fn noun(gender: Gender, number: GramNumber, case: Option<Case>) -> Self {
        Self {
            part_of_speech: PartOfSpeech::Noun,
            person: None,
            number: Some(number),
            gender: Some(gender),
            tense: None,
            voice: None,
            mood: None,
            case,
            hebrew_stem: None,
        }
    }

    pub fn verb(
        person: Person,
        number: GramNumber,
        tense: Tense,
        voice: Voice,
        mood: Mood,
    ) -> Self {
        Self {
            part_of_speech: PartOfSpeech::Verb,
            person: Some(person),
            number: Some(number),
            gender: None,
            tense: Some(tense),
            voice: Some(voice),
            mood: Some(mood),
            case: None,
            hebrew_stem: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_noun_morphology() {
        let morph = Morphology::noun(
            Gender::Masculine,
            GramNumber::Singular,
            Some(Case::Nominative),
        );
        assert_eq!(morph.part_of_speech, PartOfSpeech::Noun);
        assert_eq!(morph.gender, Some(Gender::Masculine));
    }

    #[test]
    fn test_verb_morphology() {
        let morph = Morphology::verb(
            Person::Third,
            GramNumber::Singular,
            Tense::Aorist,
            Voice::Active,
            Mood::Indicative,
        );
        assert_eq!(morph.part_of_speech, PartOfSpeech::Verb);
        assert_eq!(morph.tense, Some(Tense::Aorist));
    }
}
