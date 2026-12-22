#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

mod error;
mod grammar;
mod iri;
mod names;
mod prologue;
mod span;
mod statement;

pub use error::{
    NameKind,
    SyntaxNameError,
};
pub use iri::{
    Iri,
    IriReference,
    PrefixedName,
};
pub use names::{
    LocalName,
    PrefixName,
    Variable,
    VariableName,
    VariableSigil,
};
pub use prologue::{
    Declaration,
    Prologue,
    SparqlVersion,
    VersionLabel,
};
pub use span::{
    Span,
    SpanError,
};
pub use statement::{
    QueryForm,
    StatementHead,
    StatementKind,
    UpdateOperationKind,
};
