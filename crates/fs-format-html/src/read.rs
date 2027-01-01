//! From an element to the one command.
//!
//! Pattern: Adapter (the element's parts to a [`Command`]).

use fs_core_command::{Command, Mode};
use fs_core_format::label_to_show;
use fs_format_target::parse as parse_target;

use crate::element::{CLOSE, DOCUMENT_MAX, ELEMENT_MAX, FOUND_MAX, OPEN, Parts, read_one, window};
use crate::error::{HtmlError, Problem};

/// One `<fs-object>` element of a text: its label and what it asks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// The `label` attribute, else the text inside the element; never part of the command.
    pub label: String,
    /// The command, or the refusal of its syntax.
    pub command: Result<Command, HtmlError>,
}

fn command_of(parts: &Parts) -> Result<Command, HtmlError> {
    let mode = match parts.mode.as_deref() {
        None | Some("render") => Mode::Render,
        Some("act") => Mode::Act,
        Some(_) => return Err(HtmlError::new(Problem::UnknownMode)),
    };
    let text = parts
        .target
        .as_deref()
        .ok_or_else(|| HtmlError::new(Problem::MissingTarget))?;
    let (target, params) = parse_target(text).map_err(|e| HtmlError::new(Problem::Target(e)))?;
    Command::new(mode, target, params).map_err(|e| HtmlError::new(Problem::Command(e)))
}

/// The next `<fs-object` at or after `from`, any case, found in one linear pass (the document is never lower cased).
fn next_open(document: &str, from: usize) -> Option<usize> {
    document.as_bytes()[from..]
        .windows(OPEN.len())
        .position(|w| w.eq_ignore_ascii_case(OPEN.as_bytes()))
        .map(|i| from + i)
}

/// The command of a text that is exactly one `<fs-object>` element (spaces around it do not matter).
///
/// # Errors
/// Any fault of [`Problem`].
pub fn parse(text: &str) -> Result<Command, HtmlError> {
    let text = text.trim();
    if text.len() > ELEMENT_MAX {
        return Err(HtmlError::new(Problem::TooLong));
    }
    let (parts, used) = read_one(text)?;
    if used != text.len() {
        return Err(HtmlError::new(Problem::NotOneElement));
    }
    command_of(&parts)
}

/// Every `<fs-object>` element of an html text, in reading order. Everything outside the elements is ignored. A
/// bad element is a refused item, not a failure of the whole text.
///
/// # Errors
/// The text is longer than the bound, or holds more than the allowed number of elements.
pub fn elements(document: &str) -> Result<Vec<Found>, HtmlError> {
    if document.len() > DOCUMENT_MAX {
        return Err(HtmlError::new(Problem::TooLong));
    }
    let mut found = Vec::new();
    let mut at = 0;
    while let Some(start) = next_open(document, at) {
        let (item, step) = match read_one(&document[start..]) {
            Ok((parts, used)) => {
                let label = parts.label.clone().unwrap_or_else(|| parts.content.clone());
                (
                    Found {
                        label: label_to_show(&label),
                        command: command_of(&parts),
                    },
                    used,
                )
            }
            Err(error) => {
                // Skip past this element's closing tag if it is inside the element bound, else past the tag name.
                let (end, _) = window(&document[start..]);
                let lowered = document[start..start + end].to_ascii_lowercase();
                let skip = lowered.find(CLOSE).map_or(OPEN.len(), |i| i + CLOSE.len());
                (
                    Found {
                        label: String::new(),
                        command: Err(error),
                    },
                    skip,
                )
            }
        };
        if found.len() == FOUND_MAX {
            return Err(HtmlError::new(Problem::TooManyElements));
        }
        found.push(item);
        at = start + step;
    }
    Ok(found)
}
