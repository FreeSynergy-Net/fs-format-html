//! The element itself: tag, attributes, content. A closed grammar, hand read.
//!
//! Pattern: Parser (one pass over the bytes; no general HTML).

use crate::error::{HtmlError, Problem};

/// The longest text read, in bytes (a code ceiling).
pub const DOCUMENT_MAX: usize = 1 << 20;
/// The longest single element, in bytes (a code ceiling).
pub const ELEMENT_MAX: usize = 8192;
/// The most elements read from one text (a code ceiling).
pub const FOUND_MAX: usize = 1024;

pub(crate) const OPEN: &str = "<fs-object";
pub(crate) const CLOSE: &str = "</fs-object>";

/// The parts of one element.
pub(crate) struct Parts {
    pub target: Option<String>,
    pub mode: Option<String>,
    pub label: Option<String>,
    pub content: String,
}

fn bad(problem: Problem) -> HtmlError {
    HtmlError::new(problem)
}

/// The five entities of the closed grammar; any other `&` stays as written.
pub(crate) fn decode(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// Read the attributes between `<fs-object` and `>`.
fn attributes(tag: &str) -> Result<Vec<(String, String)>, HtmlError> {
    let mut found = Vec::new();
    let mut rest = tag.trim_start();
    while !rest.is_empty() {
        let name_end = rest
            .find(|c: char| c == '=' || c.is_ascii_whitespace())
            .ok_or_else(|| bad(Problem::BadTag))?;
        let name = rest[..name_end].to_ascii_lowercase();
        let after = rest[name_end..].trim_start();
        let after = after
            .strip_prefix('=')
            .ok_or_else(|| bad(Problem::BadTag))?;
        let after = after.trim_start();
        let quote = after
            .chars()
            .next()
            .filter(|c| *c == '"' || *c == '\'')
            .ok_or_else(|| bad(Problem::BadTag))?;
        let value_and_rest = &after[1..];
        let close = value_and_rest
            .find(quote)
            .ok_or_else(|| bad(Problem::BadTag))?;
        found.push((name, decode(&value_and_rest[..close])));
        rest = value_and_rest[close + 1..].trim_start();
    }
    Ok(found)
}

/// The part of `text` an element may take: at most [`ELEMENT_MAX`] bytes, cut at a character boundary. The second value
/// says whether the text went on past it.
pub(crate) fn window(text: &str) -> (usize, bool) {
    let end = text.floor_char_boundary(ELEMENT_MAX.min(text.len()));
    (end, end < text.len())
}

/// Read ONE element that starts at the start of `text` and return it with the byte length it took. Only the first
/// [`ELEMENT_MAX`] bytes are looked at and lower cased (never the rest of the document).
pub(crate) fn read_one(text: &str) -> Result<(Parts, usize), HtmlError> {
    let (end, truncated) = window(text);
    let text = &text[..end];
    let lowered = text.to_ascii_lowercase();
    let lower = lowered.as_str();
    // Past the bound without a close: too long; inside the text: the element is not well formed.
    let missing = |problem: Problem| bad(if truncated { Problem::TooLong } else { problem });
    if !lower.starts_with(OPEN) {
        return Err(bad(Problem::NotOneElement));
    }
    let after_name = &text[OPEN.len()..];
    // The tag name must end here: a space or the end of the tag.
    if !after_name.starts_with(|c: char| c.is_ascii_whitespace() || c == '>') {
        return Err(bad(Problem::NotOneElement));
    }
    let tag_end = after_name
        .find('>')
        .ok_or_else(|| missing(Problem::BadTag))?;
    let tag = &after_name[..tag_end];
    if tag.trim_end().ends_with('/') {
        return Err(bad(Problem::BadTag));
    }
    let attrs = attributes(tag)?;
    let body_start = OPEN.len() + tag_end + 1;
    let close_at = lower[body_start..]
        .find(CLOSE)
        .ok_or_else(|| missing(Problem::NotOneElement))?;
    let content = &text[body_start..body_start + close_at];
    if content.contains('<') {
        return Err(bad(Problem::ChildElement));
    }
    let used = body_start + close_at + CLOSE.len();
    let mut parts = Parts {
        target: None,
        mode: None,
        label: None,
        content: decode(content).trim().to_owned(),
    };
    for (name, value) in attrs {
        let slot = match name.as_str() {
            "target" => &mut parts.target,
            "mode" => &mut parts.mode,
            "label" => &mut parts.label,
            _ => return Err(bad(Problem::UnknownAttribute)),
        };
        if slot.replace(value).is_some() {
            return Err(bad(Problem::DuplicateAttribute));
        }
    }
    Ok((parts, used))
}
