use std::fmt;

use crate::{
    IriReference,
    PrefixedName,
};

/// The two ways a statement can spell an IRI: the grammar's `iri`.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Iri {
    /// `<...>`
    Reference(IriReference),
    /// `prefix:local`
    Prefixed(PrefixedName),
}

impl From<IriReference> for Iri {
    fn from(reference: IriReference) -> Self {
        Self::Reference(reference)
    }
}

impl From<PrefixedName> for Iri {
    fn from(name: PrefixedName) -> Self {
        Self::Prefixed(name)
    }
}

impl fmt::Display for Iri {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Reference(reference) => reference.fmt(formatter),
            Self::Prefixed(name) => name.fmt(formatter),
        }
    }
}
