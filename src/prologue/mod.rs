//! The prologue of a statement: `BASE`, `PREFIX` and `VERSION`.

mod declaration;
mod version;

pub use declaration::{
    Declaration,
    Prologue,
};
pub use version::{
    SparqlVersion,
    VersionLabel,
};
