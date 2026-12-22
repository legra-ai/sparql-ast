use std::fmt;
use std::str::FromStr;

use crate::{
    NameKind,
    SyntaxNameError,
};

/// The IRI reference between the `<` and `>` of an `IRIREF`, with any `\u` and
/// `\U` escapes already decoded.
///
/// It may be relative. Resolving it against a base IRI is left to the caller.
///
/// ```
/// use sparql_ast::IriReference;
///
/// let iri: IriReference = "http://example.org/ns#".parse()?;
/// assert!(iri.has_scheme());
/// assert_eq!(iri.to_string(), "<http://example.org/ns#>");
/// assert!("not an IRI".parse::<IriReference>().is_err());
/// # Ok::<(), sparql_ast::SyntaxNameError>(())
/// ```
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct IriReference(String);

impl IriReference {
    /// Validates `value` against the characters `IRIREF` excludes and against
    /// the generic syntax of RFC 3987.
    ///
    /// # Errors
    ///
    /// Returns [`SyntaxNameError`] when either rule is broken.
    pub fn try_new(value: impl Into<String>) -> Result<Self, SyntaxNameError> {
        let value = value.into();
        if let Some((offset, character)) = value.char_indices().find(|&(_, character)| {
            character <= ' '
                || matches!(
                    character,
                    '<' | '>' | '"' | '{' | '}' | '|' | '^' | '`' | '\\'
                )
        }) {
            return Err(SyntaxNameError::Character {
                kind: NameKind::IriReference,
                character,
                offset,
            });
        }
        if let Err(error) = iri_rfc3987::IriRef::parse(value.as_str()) {
            return Err(SyntaxNameError::Rfc3987 {
                offset: error.index(),
            });
        }
        Ok(Self(value))
    }

    /// The reference, without angle brackets.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether the reference starts with a scheme, so that it needs no base.
    #[must_use]
    pub fn has_scheme(&self) -> bool {
        iri_rfc3987::IriRef::parse(self.0.as_str()).is_ok_and(|reference| reference.has_scheme())
    }
}

impl FromStr for IriReference {
    type Err = SyntaxNameError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::try_new(value)
    }
}

impl fmt::Display for IriReference {
    /// Writes the reference between angle brackets.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "<{}>", self.0)
    }
}
