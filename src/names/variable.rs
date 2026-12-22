use std::fmt;
use std::hash::{
    Hash,
    Hasher,
};
use std::str::FromStr;

use crate::grammar::{
    is_pn_chars_u,
    is_varname_rest,
};
use crate::{
    NameKind,
    SyntaxNameError,
};

/// A `VARNAME`: the name of a variable without `?` or `$`.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct VariableName(String);

impl VariableName {
    /// Validates `name` against the `VARNAME` production.
    ///
    /// # Errors
    ///
    /// Returns [`SyntaxNameError`] when `name` is empty or holds a character
    /// that `VARNAME` does not allow.
    pub fn try_new(name: impl Into<String>) -> Result<Self, SyntaxNameError> {
        let name = name.into();
        let kind = NameKind::Variable;
        if name.is_empty() {
            return Err(SyntaxNameError::Empty { kind });
        }
        for (offset, character) in name.char_indices() {
            let allowed = if offset == 0 {
                is_pn_chars_u(character) || character.is_ascii_digit()
            } else {
                is_varname_rest(character)
            };
            if !allowed {
                return Err(SyntaxNameError::Character {
                    kind,
                    character,
                    offset,
                });
            }
        }
        Ok(Self(name))
    }

    /// The name as written, without a sigil.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for VariableName {
    type Err = SyntaxNameError;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::try_new(name)
    }
}

impl fmt::Display for VariableName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// The character that introduces a variable.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum VariableSigil {
    /// `?name`
    #[default]
    Question,
    /// `$name`
    Dollar,
}

impl VariableSigil {
    /// The sigil as a character.
    #[must_use]
    pub const fn as_char(self) -> char {
        match self {
            Self::Question => '?',
            Self::Dollar => '$',
        }
    }
}

/// A variable as written in a statement.
///
/// `?x` and `$x` are the same variable, so equality and hashing look at the
/// name only. The sigil is kept so that text can be written back as it was.
///
/// ```
/// use sparql_ast::Variable;
///
/// let question: Variable = "?name".parse()?;
/// let dollar: Variable = "$name".parse()?;
/// assert_eq!(question, dollar);
/// assert_eq!(dollar.to_string(), "$name");
/// # Ok::<(), sparql_ast::SyntaxNameError>(())
/// ```
#[derive(Clone, Debug)]
pub struct Variable {
    name: VariableName,
    sigil: VariableSigil,
}

impl Variable {
    /// A variable with the given name and sigil.
    #[must_use]
    pub const fn new(name: VariableName, sigil: VariableSigil) -> Self {
        Self { name, sigil }
    }

    /// The name, without the sigil.
    #[must_use]
    pub const fn name(&self) -> &VariableName {
        &self.name
    }

    /// The sigil used in the source text.
    #[must_use]
    pub const fn sigil(&self) -> VariableSigil {
        self.sigil
    }
}

impl FromStr for Variable {
    type Err = SyntaxNameError;

    /// Reads a `VAR1` or `VAR2` token. Offsets in errors count from the name.
    fn from_str(token: &str) -> Result<Self, Self::Err> {
        let mut characters = token.chars();
        let sigil = match characters.next() {
            Some('?') => VariableSigil::Question,
            Some('$') => VariableSigil::Dollar,
            _ => return Err(SyntaxNameError::MissingSigil),
        };
        let name = VariableName::try_new(characters.as_str())?;
        Ok(Self::new(name, sigil))
    }
}

impl PartialEq for Variable {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl Eq for Variable {}

impl Hash for Variable {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.name.hash(state);
    }
}

impl fmt::Display for Variable {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}{}", self.sigil.as_char(), self.name)
    }
}
