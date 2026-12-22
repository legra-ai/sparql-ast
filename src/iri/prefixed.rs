use std::fmt;
use std::str::FromStr;

use crate::{
    LocalName,
    PrefixName,
    SyntaxNameError,
};

/// A prefixed name such as `foaf:name`, `:name` or `foaf:`.
///
/// ```
/// use sparql_ast::PrefixedName;
///
/// let name: PrefixedName = "foaf:name".parse()?;
/// assert_eq!(name.prefix().as_str(), "foaf");
/// assert_eq!(name.local().as_str(), "name");
/// # Ok::<(), sparql_ast::SyntaxNameError>(())
/// ```
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct PrefixedName {
    prefix: PrefixName,
    local: LocalName,
}

impl PrefixedName {
    /// Joins an already validated prefix and local name.
    #[must_use]
    pub const fn new(prefix: PrefixName, local: LocalName) -> Self {
        Self { prefix, local }
    }

    /// The part before the `:`.
    #[must_use]
    pub const fn prefix(&self) -> &PrefixName {
        &self.prefix
    }

    /// The part after the `:`.
    #[must_use]
    pub const fn local(&self) -> &LocalName {
        &self.local
    }
}

impl FromStr for PrefixedName {
    type Err = SyntaxNameError;

    /// Splits at the first `:`. Offsets in errors count from the failing part.
    fn from_str(token: &str) -> Result<Self, Self::Err> {
        let (prefix, local) = token.split_once(':').ok_or(SyntaxNameError::MissingColon)?;
        Ok(Self::new(
            PrefixName::try_new(prefix)?,
            LocalName::try_new(local)?,
        ))
    }
}

impl fmt::Display for PrefixedName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}:{}", self.prefix, self.local)
    }
}
