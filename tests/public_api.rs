//! The public names and the grammar rules they enforce.

use std::collections::HashSet;

use sparql_ast::{
    Declaration,
    Iri,
    IriReference,
    LocalName,
    NameKind,
    PrefixName,
    PrefixedName,
    Prologue,
    QueryForm,
    Span,
    SparqlVersion,
    StatementHead,
    StatementKind,
    SyntaxNameError,
    UpdateOperationKind,
    Variable,
    VariableName,
    VersionLabel,
};

#[test]
fn variable_names_follow_varname() {
    for accepted in ["x", "_x", "0", "a1_b", "é", "a\u{0301}", "a\u{203F}b"] {
        assert!(VariableName::try_new(accepted).is_ok(), "{accepted:?}");
    }
    for rejected in ["", "a-b", "a.b", "a b", "?a", "\u{0301}a", "a:b"] {
        assert!(VariableName::try_new(rejected).is_err(), "{rejected:?}");
    }
    assert_eq!("x".parse::<Variable>(), Err(SyntaxNameError::MissingSigil));
}

#[test]
fn both_sigils_name_one_variable() -> Result<(), SyntaxNameError> {
    let set: HashSet<Variable> = ["?x".parse()?, "$x".parse()?].into_iter().collect();
    assert_eq!(set.len(), 1);
    Ok(())
}

#[test]
fn prefixes_follow_pn_prefix() {
    for accepted in ["", "a", "foaf", "a.b", "a-1", "a_b", "é"] {
        assert!(PrefixName::try_new(accepted).is_ok(), "{accepted:?}");
    }
    for rejected in ["1a", "_a", ".a", "a.", "a:b", "a b", "-a"] {
        assert!(PrefixName::try_new(rejected).is_err(), "{rejected:?}");
    }
}

#[test]
fn local_names_follow_pn_local() {
    for accepted in [
        "", "a", "1", "_", ":", "a:b", "a.b", "a-", "%20", "a%2F", r"\.", r"a\/b", r"a\.",
    ] {
        assert!(LocalName::try_new(accepted).is_ok(), "{accepted:?}");
    }
    for rejected in [
        ".a", "a.", "-a", "a b", "%2", "%GG", r"\a", "\\", "a/b", "a#b",
    ] {
        assert!(LocalName::try_new(rejected).is_err(), "{rejected:?}");
    }
}

#[test]
fn local_name_escapes_are_removed_but_percent_encodings_stay() -> Result<(), SyntaxNameError> {
    assert_eq!(LocalName::try_new(r"a\/b%20\%")?.unescaped(), "a/b%20%");
    Ok(())
}

#[test]
fn iri_references_follow_iriref_and_rfc_3987() {
    for accepted in [
        "",
        "#",
        "a/b",
        "http://example.org/x?y#z",
        "urn:x:y",
        "http://ex.org/é",
    ] {
        assert!(IriReference::try_new(accepted).is_ok(), "{accepted:?}");
    }
    for rejected in [
        "a b", "a<b", "a>b", "a\"b", "a{b", "a|b", "a^b", "a`b", "a\\b", "a\nb",
    ] {
        assert!(
            matches!(
                IriReference::try_new(rejected),
                Err(SyntaxNameError::Character {
                    kind: NameKind::IriReference,
                    ..
                })
            ),
            "{rejected:?}"
        );
    }
    assert!(matches!(
        IriReference::try_new("abc##def"),
        Err(SyntaxNameError::Rfc3987 { .. })
    ));
}

#[test]
fn an_iri_writes_itself_as_it_is_spelled() -> Result<(), SyntaxNameError> {
    let reference = Iri::from(IriReference::try_new("a/b")?);
    let prefixed = Iri::from("ex:a".parse::<PrefixedName>()?);
    assert_eq!(format!("{reference} {prefixed}"), "<a/b> ex:a");
    assert_eq!(
        "ex".parse::<PrefixedName>(),
        Err(SyntaxNameError::MissingColon)
    );
    Ok(())
}

#[test]
fn prologue_lookups_take_the_last_declaration() -> Result<(), Box<dyn std::error::Error>> {
    let span = Span::try_new(0, 0)?;
    let prefix = PrefixName::try_new("ex")?;
    let prologue = Prologue::new(vec![
        Declaration::Prefix {
            prefix: prefix.clone(),
            iri: IriReference::try_new("a:one")?,
            span,
        },
        Declaration::Version {
            label: VersionLabel::new("1.2-basic"),
            span,
        },
        Declaration::Base {
            iri: IriReference::try_new("http://example.org/")?,
            span,
        },
        Declaration::Prefix {
            prefix: prefix.clone(),
            iri: IriReference::try_new("a:two")?,
            span,
        },
    ]);
    assert_eq!(
        prologue.namespace(&prefix).map(IriReference::as_str),
        Some("a:two")
    );
    assert_eq!(prologue.base().map(IriReference::has_scheme), Some(true));
    assert_eq!(
        prologue.version().and_then(VersionLabel::known),
        Some(SparqlVersion::V1_2Basic)
    );
    assert_eq!(VersionLabel::new("9").known(), None);
    Ok(())
}

#[test]
fn statement_kinds_know_whether_they_change_data() {
    for form in QueryForm::ALL {
        assert!(StatementKind::from(form).is_read_only());
        assert!(!StatementKind::from(form).is_update_request());
    }
    for operation in UpdateOperationKind::ALL {
        assert!(!StatementKind::from(operation).is_read_only());
        assert!(StatementKind::from(operation).is_update_request());
    }
    assert!(StatementKind::EmptyUpdate.is_read_only());
    assert_eq!(
        UpdateOperationKind::ALL
            .iter()
            .filter(|operation| operation.is_graph_management())
            .count(),
        5
    );
}

#[test]
fn an_empty_update_has_no_keyword() {
    let head = StatementHead::empty_update(Prologue::default());
    assert_eq!(head.keyword_span(), None);
    assert_eq!(head.kind(), StatementKind::EmptyUpdate);
}
