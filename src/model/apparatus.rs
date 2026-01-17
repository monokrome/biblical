use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Variant {
    pub readings: Vec<VariantReading>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VariantReading {
    pub text: String,
    pub witnesses: Vec<Witness>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_original: Option<bool>,
}

impl VariantReading {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            witnesses: Vec::new(),
            is_original: None,
        }
    }

    pub fn with_witness(mut self, witness: Witness) -> Self {
        self.witnesses.push(witness);
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Witness {
    pub siglum: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub witness_type: Option<WitnessType>,
}

impl Witness {
    pub fn manuscript(siglum: impl Into<String>) -> Self {
        Self {
            siglum: siglum.into(),
            name: None,
            witness_type: Some(WitnessType::Manuscript),
        }
    }

    pub fn papyrus(number: u16) -> Self {
        Self {
            siglum: format!("P{}", number),
            name: None,
            witness_type: Some(WitnessType::Papyrus),
        }
    }

    pub fn uncial(siglum: impl Into<String>) -> Self {
        Self {
            siglum: siglum.into(),
            name: None,
            witness_type: Some(WitnessType::Uncial),
        }
    }

    pub fn minuscule(number: u16) -> Self {
        Self {
            siglum: number.to_string(),
            name: None,
            witness_type: Some(WitnessType::Minuscule),
        }
    }

    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WitnessType {
    Papyrus,
    Uncial,
    Minuscule,
    Manuscript,
    Lectionary,
    Version,
    Father,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_witness_builders() {
        let p46 = Witness::papyrus(46).with_name("Chester Beatty II");
        assert_eq!(p46.siglum, "P46");
        assert_eq!(p46.name, Some("Chester Beatty II".to_string()));

        let sinaiticus = Witness::uncial("א").with_name("Codex Sinaiticus");
        assert_eq!(sinaiticus.siglum, "א");
    }

    #[test]
    fn test_variant_reading() {
        let reading = VariantReading::new("θεός")
            .with_witness(Witness::papyrus(66))
            .with_witness(Witness::uncial("א"));

        assert_eq!(reading.text, "θεός");
        assert_eq!(reading.witnesses.len(), 2);
    }
}
