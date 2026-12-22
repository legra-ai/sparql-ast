use std::fmt;
use std::str::FromStr;

use crate::grammar::{
    is_pn_chars,
    is_pn_chars_base,
};
use crate::{
    NameKind,
    SyntaxNameError,
};

/// A `PN_PREFIX`, without the `:`. The empty prefix is allowed, as in `:name`.
#[derive(Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct PrefixName(String);

impl PrefixName {
    /// Validates `prefix` against `PN_PREFIX?`.
    ///
    /// # Errors
    ///
    /// Returns [`SyntaxNameError`] when the prefix holds a character that is
    /// not allowed where it stands. A prefix cannot end with `.`.
    pub fn try_new(prefix: impl Into<String>) -> Result<Self, SyntaxNameError> {
        let prefix = prefix.into();
        let length = prefix.len();
        for (offset, character) in prefix.char_indices() {
            let allowed = if offset == 0 {
                is_pn_chars_base(character)
            } else if character == '.' {
                offset + 1 < length
            } else {
                is_pn_chars(character)
            };
            if !allowed {
                return Err(SyntaxNameError::Character {
                    kind: NameKind::Prefix,
                    character,
                    offset,
                });
            }
        }
        Ok(Self(prefix))
    }

    /// The prefix, without the `:`.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for PrefixName {
    type Err = SyntaxNameError;

    fn from_str(prefix: &str) -> Result<Self, Self::Err> {
        Self::try_new(prefix)
    }
}

impl fmt::Display for PrefixName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
