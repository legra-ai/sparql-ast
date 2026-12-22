use std::fmt;

/// Which kind of name or reference was being validated.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum NameKind {
    /// The name of a variable, without `?` or `$`.
    Variable,
    /// The prefix of a prefixed name, without the `:`.
    Prefix,
    /// The local part of a prefixed name.
    Local,
    /// The IRI reference between `<` and `>`.
    IriReference,
}

impl fmt::Display for NameKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Variable => "variable name",
            Self::Prefix => "prefix",
            Self::Local => "local name",
            Self::IriReference => "IRI reference",
        })
    }
}

/// Why a name or reference is not allowed by the SPARQL 1.2 grammar.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum SyntaxNameError {
    /// The value is empty where the grammar requires at least one character.
    #[error("the {kind} is empty")]
    Empty {
        /// What was validated.
        kind: NameKind,
    },
    /// A character is not allowed at this position.
    #[error("{character:?} is not allowed at byte {offset} of the {kind}")]
    Character {
        /// What was validated.
        kind: NameKind,
        /// The rejected character.
        character: char,
        /// Its byte offset inside the validated value.
        offset: usize,
    },
    /// A variable token does not start with `?` or `$`.
    #[error("a variable starts with '?' or '$'")]
    MissingSigil,
    /// A prefixed name has no `:`.
    #[error("a prefixed name needs a ':' between its prefix and local name")]
    MissingColon,
    /// The IRI reference does not follow the generic syntax of RFC 3987.
    #[error("the IRI reference breaks RFC 3987 at byte {offset}")]
    Rfc3987 {
        /// The byte offset at which RFC 3987 parsing failed.
        offset: usize,
    },
}
