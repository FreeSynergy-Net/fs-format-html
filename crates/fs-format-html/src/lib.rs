//! The html format: the element `<fs-object>` as a command.
//!
//! Pattern: Adapter (a closed element to the one [`Command`]); the target text grammar is the one of
//! `fs-format-target`, so every notation gives the same bytes.

mod element;
mod error;
mod read;

pub use element::{DOCUMENT_MAX, ELEMENT_MAX, FOUND_MAX};
pub use error::{HtmlError, Problem};
pub use read::{Found, elements, parse};

/// The name of this format in a refusal (`html-fs-object-syntax`).
pub const FORMAT_NAME: &str = "html-fs-object";
