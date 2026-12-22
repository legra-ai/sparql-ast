//! IRI references and prefixed names.

mod prefixed;
mod reference;
mod term;

pub use prefixed::PrefixedName;
pub use reference::IriReference;
pub use term::Iri;
