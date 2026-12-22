//! What kind of statement a text is.

mod head;
mod kind;

pub use head::StatementHead;
pub use kind::{
    QueryForm,
    StatementKind,
    UpdateOperationKind,
};
