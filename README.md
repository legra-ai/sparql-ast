# sparql-ast

[![Crates.io](https://img.shields.io/crates/v/sparql-ast.svg)](https://crates.io/crates/sparql-ast)
[![Documentation](https://docs.rs/sparql-ast/badge.svg)](https://docs.rs/sparql-ast)
[![CI](https://github.com/legra-ai/sparql-ast/actions/workflows/ci.yml/badge.svg)](https://github.com/legra-ai/sparql-ast/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](https://github.com/legra-ai/sparql-ast#license)

Typed abstract syntax tree (AST) for [SPARQL 1.2](https://www.w3.org/TR/sparql12-query/)
statements. A statement either reads data (a query) or changes it (an
[update request](https://www.w3.org/TR/sparql12-update/)).

The crate holds types and their validation rules. It has no parser; the sibling
crate [`sparql-codec`](https://github.com/legra-ai/sparql-codec) reads text.

This is an early version. It covers only the beginning of a statement, and the
API will change.

## What is here today

- `Span`: byte ranges into the source text.
- `VariableName` and `Variable` (`?x` and `$x` are the same variable).
- `PrefixName`, `LocalName` and `PrefixedName`.
- `IriReference`, checked against the `IRIREF` production and
  [RFC 3987](https://www.rfc-editor.org/rfc/rfc3987) through
  [`iri-rfc3987`](https://crates.io/crates/iri-rfc3987); and `Iri`, either
  spelling of an IRI.
- `Prologue`: the `BASE`, `PREFIX` and `VERSION` declarations.
- `StatementKind`: the query forms and the update operations.
- `StatementHead`: a prologue together with the statement kind.

```rust
use sparql_ast::{PrefixedName, QueryForm, StatementKind, Variable};

let name: PrefixedName = "foaf:name".parse()?;
let variable: Variable = "?name".parse()?;
assert_eq!(format!("{variable} {name}"), "?name foaf:name");
assert!(StatementKind::Query(QueryForm::Select).is_read_only());
# Ok::<(), sparql_ast::SyntaxNameError>(())
```

## Planned

The rest of the SPARQL 1.2 syntax: literals and triple terms, graph patterns,
property paths, expressions, solution modifiers and the bodies of update
operations. Relative IRI resolution is not done here yet.

## Minimum Rust version

Rust 1.89.

## License

Licensed under either of the Apache License, Version 2.0
(`LICENSE-APACHE`) or the MIT License (`LICENSE-MIT`), at your option.

Made by the makers of Legra.
