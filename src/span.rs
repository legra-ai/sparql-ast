use std::fmt;
use std::ops::Range;

/// A half-open byte range into the source text of a statement.
///
/// ```
/// use sparql_ast::Span;
///
/// let span = Span::try_new(0, 3)?;
/// assert_eq!(span.text("ASK {}"), Some("ASK"));
/// # Ok::<(), sparql_ast::SpanError>(())
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Span {
    start: usize,
    end: usize,
}

/// A span that would end before it starts.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[error("span ends at byte {end}, before it starts at byte {start}")]
pub struct SpanError {
    /// The rejected start offset.
    pub start: usize,
    /// The rejected end offset.
    pub end: usize,
}

impl Span {
    /// The span from `start` up to, but not including, `end`.
    ///
    /// # Errors
    ///
    /// Returns [`SpanError`] when `end` is smaller than `start`.
    pub const fn try_new(start: usize, end: usize) -> Result<Self, SpanError> {
        if end < start {
            return Err(SpanError { start, end });
        }
        Ok(Self { start, end })
    }

    /// The empty span at `offset`. Covering two of these gives the span
    /// between the two offsets.
    #[must_use]
    pub const fn empty_at(offset: usize) -> Self {
        Self {
            start: offset,
            end: offset,
        }
    }

    /// The first byte of the span.
    #[must_use]
    pub const fn start(self) -> usize {
        self.start
    }

    /// The byte just after the span.
    #[must_use]
    pub const fn end(self) -> usize {
        self.end
    }

    /// The number of bytes covered.
    #[must_use]
    pub const fn len(self) -> usize {
        self.end - self.start
    }

    /// Whether the span covers no bytes.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.start == self.end
    }

    /// The span as a range, usable for slicing.
    #[must_use]
    pub const fn range(self) -> Range<usize> {
        self.start..self.end
    }

    /// The text the span covers, or `None` when the span lies outside `source`
    /// or cuts through a character.
    #[must_use]
    pub fn text(self, source: &str) -> Option<&str> {
        source.get(self.range())
    }

    /// The smallest span that covers both spans.
    #[must_use]
    pub fn cover(self, other: Self) -> Self {
        Self {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        }
    }
}

impl fmt::Display for Span {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}..{}", self.start, self.end)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Span,
        SpanError,
    };

    #[test]
    fn rejects_a_reversed_range() {
        assert_eq!(Span::try_new(2, 1), Err(SpanError { start: 2, end: 1 }));
    }

    #[test]
    fn text_is_none_outside_the_source_or_inside_a_character() -> Result<(), SpanError> {
        assert_eq!(Span::try_new(0, 9)?.text("ab"), None);
        assert_eq!(Span::try_new(0, 1)?.text("é"), None);
        Ok(())
    }

    #[test]
    fn cover_spans_both() -> Result<(), SpanError> {
        let covered = Span::try_new(4, 6)?.cover(Span::try_new(1, 2)?);
        assert_eq!((covered.start(), covered.end(), covered.len()), (1, 6, 5));
        assert_eq!(
            Span::empty_at(7).cover(Span::empty_at(3)),
            Span::try_new(3, 7)?
        );
        Ok(())
    }
}
