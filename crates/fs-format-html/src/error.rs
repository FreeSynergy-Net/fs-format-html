//! What can be wrong with an `<fs-object>` element.
//!
//! Pattern: Value Object (a closed list of faults; the refusal is derived from it).

use std::fmt;

use fs_core_command::{CommandError, FormatName, Refusal, RefusalCode};
use fs_format_target::TargetError;

use crate::FORMAT_NAME;

/// One fault of an element.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Problem {
    /// The text is not exactly one element, or it is not closed.
    NotOneElement,
    /// The tag is not well formed (no quotes, a self-closing tag, a broken attribute).
    BadTag,
    /// An attribute outside `target`, `mode`, `label`.
    UnknownAttribute,
    /// The same attribute twice.
    DuplicateAttribute,
    /// No `target`.
    MissingTarget,
    /// `mode` is neither `render` nor `act`.
    UnknownMode,
    /// A child or nested element (or any `<`) inside the element.
    ChildElement,
    /// A text or an element longer than its bound.
    TooLong,
    /// More elements than [`crate::FOUND_MAX`] in one text.
    TooManyElements,
    /// The `target` breaks the target grammar (also another scheme than `fs:`).
    Target(TargetError),
    /// The target is fine but the command is not.
    Command(CommandError),
}

/// A refused element.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HtmlError {
    problem: Problem,
}

impl HtmlError {
    pub(crate) const fn new(problem: Problem) -> Self {
        Self { problem }
    }

    /// The fault.
    #[must_use]
    pub const fn problem(&self) -> &Problem {
        &self.problem
    }

    /// The refusal (`html-fs-object-syntax`, or the target's own code).
    ///
    /// # Panics
    /// Never: the format name is a fixed kebab word.
    #[must_use]
    pub fn refusal(&self) -> Refusal {
        let format = FormatName::parse(FORMAT_NAME).expect("a kebab format name");
        match &self.problem {
            Problem::Target(error) => error.refusal(&format),
            other => Refusal {
                code: RefusalCode::FormatSyntax(format),
                detail: Some(other.to_string()),
            },
        }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotOneElement => f.write_str("not exactly one closed fs-object element"),
            Self::BadTag => f.write_str("the tag is not well formed"),
            Self::UnknownAttribute => f.write_str("an attribute outside target, mode and label"),
            Self::DuplicateAttribute => f.write_str("the same attribute twice"),
            Self::MissingTarget => f.write_str("no target attribute"),
            Self::UnknownMode => f.write_str("mode is neither render nor act"),
            Self::ChildElement => f.write_str("a child or nested element"),
            Self::TooLong => f.write_str("longer than its bound"),
            Self::TooManyElements => f.write_str("too many fs-object elements in one text"),
            Self::Target(error) => error.fmt(f),
            Self::Command(error) => error.fmt(f),
        }
    }
}

impl fmt::Display for HtmlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.problem.fmt(f)
    }
}

impl std::error::Error for HtmlError {}
