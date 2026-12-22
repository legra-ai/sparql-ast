//! Character classes of the SPARQL 1.2 grammar.

/// `PN_CHARS_BASE`.
pub(crate) const fn is_pn_chars_base(character: char) -> bool {
    matches!(
        character,
        'A'..='Z'
            | 'a'..='z'
            | '\u{00C0}'..='\u{00D6}'
            | '\u{00D8}'..='\u{00F6}'
            | '\u{00F8}'..='\u{02FF}'
            | '\u{0370}'..='\u{037D}'
            | '\u{037F}'..='\u{1FFF}'
            | '\u{200C}'..='\u{200D}'
            | '\u{2070}'..='\u{218F}'
            | '\u{2C00}'..='\u{2FEF}'
            | '\u{3001}'..='\u{D7FF}'
            | '\u{F900}'..='\u{FDCF}'
            | '\u{FDF0}'..='\u{FFFD}'
            | '\u{10000}'..='\u{EFFFF}'
    )
}

/// `PN_CHARS_U`.
pub(crate) const fn is_pn_chars_u(character: char) -> bool {
    character == '_' || is_pn_chars_base(character)
}

/// The characters that may continue, but not start, a `VARNAME`.
const fn is_name_continuation(character: char) -> bool {
    matches!(
        character,
        '\u{00B7}' | '\u{0300}'..='\u{036F}' | '\u{203F}'..='\u{2040}'
    )
}

/// Any character of a `VARNAME` after the first.
pub(crate) const fn is_varname_rest(character: char) -> bool {
    is_pn_chars_u(character) || character.is_ascii_digit() || is_name_continuation(character)
}

/// `PN_CHARS`.
pub(crate) const fn is_pn_chars(character: char) -> bool {
    character == '-' || is_varname_rest(character)
}

/// The characters a `PN_LOCAL_ESC` may escape.
pub(crate) const fn is_local_escapable(character: char) -> bool {
    matches!(
        character,
        '_' | '~'
            | '.'
            | '-'
            | '!'
            | '$'
            | '&'
            | '\''
            | '('
            | ')'
            | '*'
            | '+'
            | ','
            | ';'
            | '='
            | '/'
            | '?'
            | '#'
            | '@'
            | '%'
    )
}
