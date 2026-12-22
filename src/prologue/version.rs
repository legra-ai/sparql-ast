use std::fmt;

/// A SPARQL version label that SPARQL 1.2 defines.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum SparqlVersion {
    /// `1.1`
    V1_1,
    /// `1.2-basic`
    V1_2Basic,
    /// `1.2`
    V1_2,
}

impl SparqlVersion {
    /// The label as written in a `VERSION` declaration.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::V1_1 => "1.1",
            Self::V1_2Basic => "1.2-basic",
            Self::V1_2 => "1.2",
        }
    }
}

/// The string of a `VERSION` declaration, without quotes and with its escapes
/// decoded. Any string can be announced, so unknown labels are kept.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct VersionLabel(String);

impl VersionLabel {
    /// A label with the given text.
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self(label.into())
    }

    /// The label text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The defined version this label names, if it names one.
    #[must_use]
    pub fn known(&self) -> Option<SparqlVersion> {
        [
            SparqlVersion::V1_1,
            SparqlVersion::V1_2Basic,
            SparqlVersion::V1_2,
        ]
        .into_iter()
        .find(|version| version.label() == self.0)
    }
}

impl fmt::Display for VersionLabel {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
