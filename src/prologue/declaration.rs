use crate::{
    IriReference,
    PrefixName,
    Span,
    VersionLabel,
};

/// One declaration of a prologue, with the span it was read from.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Declaration {
    /// `BASE <iri>`
    Base {
        /// The base IRI.
        iri: IriReference,
        /// From the keyword to the end of the declaration.
        span: Span,
    },
    /// `PREFIX prefix: <iri>`
    Prefix {
        /// The declared prefix.
        prefix: PrefixName,
        /// The namespace IRI as written; it may be relative to the base.
        iri: IriReference,
        /// From the keyword to the end of the declaration.
        span: Span,
    },
    /// `VERSION "label"`
    Version {
        /// The announced label.
        label: VersionLabel,
        /// From the keyword to the end of the declaration.
        span: Span,
    },
}

impl Declaration {
    /// From the keyword to the end of the declaration.
    #[must_use]
    pub const fn span(&self) -> Span {
        match self {
            Self::Base { span, .. } | Self::Prefix { span, .. } | Self::Version { span, .. } => {
                *span
            }
        }
    }
}

/// The declarations before the statement keyword, in source order.
///
/// The prologue records what was written. It does not resolve relative IRIs.
/// The lookup methods scan the declarations from the end.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Prologue {
    declarations: Vec<Declaration>,
}

impl Prologue {
    /// A prologue holding `declarations` in source order.
    #[must_use]
    pub const fn new(declarations: Vec<Declaration>) -> Self {
        Self { declarations }
    }

    /// The declarations in source order.
    #[must_use]
    pub fn declarations(&self) -> &[Declaration] {
        &self.declarations
    }

    /// The namespace IRI, as written, of the last declaration of `prefix`.
    #[must_use]
    pub fn namespace(&self, prefix: &PrefixName) -> Option<&IriReference> {
        self.declarations
            .iter()
            .rev()
            .find_map(|declaration| match declaration {
                Declaration::Prefix {
                    prefix: declared,
                    iri,
                    ..
                } if declared == prefix => Some(iri),
                _ => None,
            })
    }

    /// The last declared base IRI.
    #[must_use]
    pub fn base(&self) -> Option<&IriReference> {
        self.declarations
            .iter()
            .rev()
            .find_map(|declaration| match declaration {
                Declaration::Base { iri, .. } => Some(iri),
                _ => None,
            })
    }

    /// The last announced version.
    #[must_use]
    pub fn version(&self) -> Option<&VersionLabel> {
        self.declarations
            .iter()
            .rev()
            .find_map(|declaration| match declaration {
                Declaration::Version { label, .. } => Some(label),
                _ => None,
            })
    }
}
