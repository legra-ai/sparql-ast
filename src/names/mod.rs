//! Validated names: variables, prefixes and local names.

mod local;
mod prefix;
mod variable;

pub use local::LocalName;
pub use prefix::PrefixName;
pub use variable::{
    Variable,
    VariableName,
    VariableSigil,
};
