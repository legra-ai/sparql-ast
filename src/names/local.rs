use std::fmt;
use std::str::FromStr;

use crate::grammar::{
    is_local_escapable,
    is_pn_chars,
    is_pn_chars_u,
};
use crate::{
    NameKind,
    SyntaxNameError,
};

/// A `PN_LOCAL` in its source spelling, or the empty local name, as in `ex:`.
///
/// Escapes such as `\.` are kept as written; [`LocalName::unescaped`] removes
/// them. Percent encodings such as `%20` are part of the IRI and are never
/// decoded.
#[derive(Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct LocalName(String);

/// One unit of a local name: a character, an escape or a percent encoding.
#[derive(Clone, Copy)]
enum Unit {
    Plain(char),
    Escape,
    Percent,
}

impl Unit {
    fn allowed_first(self) -> bool {
        match self {
            Self::Plain(character) => {
                character == ':' || character.is_ascii_digit() || is_pn_chars_u(character)
            }
            Self::Escape | Self::Percent => true,
        }
    }

    fn allowed_later(self, last: bool) -> bool {
        match self {
            Self::Plain('.') => !last,
            Self::Plain(character) => character == ':' || is_pn_chars(character),
            Self::Escape | Self::Percent => true,
        }
    }
}

impl LocalName {
    /// Validates `local` against `PN_LOCAL?`.
    ///
    /// # Errors
    ///
    /// Returns [`SyntaxNameError`] for a character that is not allowed where
    /// it stands, including a broken `\` escape or `%` encoding.
    pub fn try_new(local: impl Into<String>) -> Result<Self, SyntaxNameError> {
        let local = local.into();
        let mut characters = local.char_indices();
        while let Some((offset, character)) = characters.next() {
            let rejected = SyntaxNameError::Character {
                kind: NameKind::Local,
                character,
                offset,
            };
            let unit = match character {
                '\\' => match characters.next() {
                    Some((_, escaped)) if is_local_escapable(escaped) => Unit::Escape,
                    _ => return Err(rejected),
                },
                '%' => {
                    for _ in 0..2 {
                        if !characters
                            .next()
                            .is_some_and(|(_, hex)| hex.is_ascii_hexdigit())
                        {
                            return Err(rejected);
                        }
                    }
                    Unit::Percent
                }
                plain => Unit::Plain(plain),
            };
            let allowed = if offset == 0 {
                unit.allowed_first()
            } else {
                unit.allowed_later(characters.as_str().is_empty())
            };
            if !allowed {
                return Err(rejected);
            }
        }
        Ok(Self(local))
    }

    /// The local name as written, escapes included.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The local name with `\` escapes resolved, ready to append to a
    /// namespace IRI.
    #[must_use]
    pub fn unescaped(&self) -> String {
        let mut escaped = false;
        self.0
            .chars()
            .filter(|&character| {
                let keep = escaped || character != '\\';
                escaped = !keep;
                keep
            })
            .collect()
    }
}

impl FromStr for LocalName {
    type Err = SyntaxNameError;

    fn from_str(local: &str) -> Result<Self, Self::Err> {
        Self::try_new(local)
    }
}

impl fmt::Display for LocalName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
