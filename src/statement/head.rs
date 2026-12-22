use crate::{
    Prologue,
    QueryForm,
    Span,
    StatementKind,
    UpdateOperationKind,
};

/// The beginning of a statement: its prologue and the keywords that say what
/// it is.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StatementHead {
    prologue: Prologue,
    kind: StatementKind,
    keyword_span: Option<Span>,
}

impl StatementHead {
    /// The head of a query of the given form.
    #[must_use]
    pub const fn query(prologue: Prologue, form: QueryForm, keyword_span: Span) -> Self {
        Self {
            prologue,
            kind: StatementKind::Query(form),
            keyword_span: Some(keyword_span),
        }
    }

    /// The head of an update request that starts with `operation`.
    #[must_use]
    pub const fn update(
        prologue: Prologue,
        operation: UpdateOperationKind,
        keyword_span: Span,
    ) -> Self {
        Self {
            prologue,
            kind: StatementKind::Update(operation),
            keyword_span: Some(keyword_span),
        }
    }

    /// The head of an update request with no operation.
    #[must_use]
    pub const fn empty_update(prologue: Prologue) -> Self {
        Self {
            prologue,
            kind: StatementKind::EmptyUpdate,
            keyword_span: None,
        }
    }

    /// The declarations before the keywords.
    #[must_use]
    pub const fn prologue(&self) -> &Prologue {
        &self.prologue
    }

    /// What the statement does.
    #[must_use]
    pub const fn kind(&self) -> StatementKind {
        self.kind
    }

    /// The keywords that decided the kind, such as `SELECT` or `INSERT DATA`.
    /// `None` for an empty update request.
    #[must_use]
    pub const fn keyword_span(&self) -> Option<Span> {
        self.keyword_span
    }
}
