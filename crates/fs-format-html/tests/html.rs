//! The html format: the closed element, every refusal, the bounds, and the same bytes as the command line and the
//! markdown format.

use fs_core_command::{Mode, RefusalCode, encode};
use fs_format_html::{DOCUMENT_MAX, ELEMENT_MAX, FOUND_MAX, Problem, elements, parse};

fn problem(text: &str) -> Problem {
    parse(text).unwrap_err().problem().clone()
}

#[test]
fn render_is_the_default_and_act_is_asked_for() {
    let render = parse(r#"<fs-object target="fs:program/calendars">fallback</fs-object>"#).unwrap();
    assert_eq!(render.mode(), Mode::Render);
    let act = parse(r#"<fs-object target="fs:event.create" mode="act">go</fs-object>"#).unwrap();
    assert_eq!(act.mode(), Mode::Act);
}

#[test]
fn the_label_is_the_attribute_else_the_text() {
    let found = elements(r#"<fs-object target="fs:event.create" label="named">text</fs-object> <fs-object target="fs:event.list">just text</fs-object>"#).unwrap();
    assert_eq!(found[0].label, "named");
    assert_eq!(found[1].label, "just text");
}

#[test]
fn single_quotes_case_and_entities_are_read() {
    let c = parse("<FS-OBJECT TARGET='fs:event.create?a=x%26y' MODE='act'>t &amp; u</FS-OBJECT>")
        .unwrap();
    assert_eq!(c.mode(), Mode::Act);
}

#[test]
fn every_refusal_is_one_row() {
    assert_eq!(
        problem(r#"<fs-object target="fs:event.create" style="x">a</fs-object>"#),
        Problem::UnknownAttribute
    );
    assert_eq!(
        problem(r#"<fs-object target="fs:event.create" onclick="x">a</fs-object>"#),
        Problem::UnknownAttribute
    );
    assert_eq!(
        problem(r#"<fs-object target="fs:event.create" target="fs:event.list">a</fs-object>"#),
        Problem::DuplicateAttribute
    );
    assert_eq!(
        problem(r#"<fs-object mode="act">a</fs-object>"#),
        Problem::MissingTarget
    );
    assert_eq!(
        problem(r#"<fs-object target="fs:event.create" mode="peek">a</fs-object>"#),
        Problem::UnknownMode
    );
    assert_eq!(
        problem(r#"<fs-object target="fs:event.create"><b>a</b></fs-object>"#),
        Problem::ChildElement
    );
    assert_eq!(
        problem(
            r#"<fs-object target="fs:event.create"><fs-object target="fs:event.list">a</fs-object></fs-object>"#
        ),
        Problem::ChildElement
    );
    assert_eq!(
        problem("<fs-object target=fs:event.create>a</fs-object>"),
        Problem::BadTag
    );
    assert_eq!(
        problem(r#"<fs-object target="fs:event.create"/>"#),
        Problem::BadTag
    );
    assert_eq!(
        problem(r#"<fs-object target="fs:event.create">never closed"#),
        Problem::NotOneElement
    );
    assert_eq!(
        problem(r#"<fs-objects target="fs:event.create">a</fs-objects>"#),
        Problem::NotOneElement
    );
    assert_eq!(
        problem(r#"<fs-object target="fs:event.create">a</fs-object> trailing"#),
        Problem::NotOneElement
    );
    assert!(matches!(
        problem(r#"<fs-object target="https://example.org">a</fs-object>"#),
        Problem::Target(_)
    ));
}

#[test]
fn a_refused_element_says_html_fs_object_syntax() {
    let refusal = parse(r#"<fs-object target="fs:event.create" style="x">a</fs-object>"#)
        .unwrap_err()
        .refusal();
    assert!(matches!(refusal.code, RefusalCode::FormatSyntax(_)));
    assert_eq!(refusal.code.as_text(), "html-fs-object-syntax");
}

#[test]
fn a_bad_element_does_not_hide_the_good_ones() {
    let found = elements(r#"<p>x</p><fs-object target="fs:event.create" style="x">a</fs-object><fs-object target="fs:event.list">b</fs-object>"#).unwrap();
    assert_eq!(found.len(), 2);
    assert!(found[0].command.is_err());
    assert!(found[1].command.is_ok());
}

#[test]
fn the_same_command_gives_the_same_bytes_in_all_four_notations() {
    use fs_format_command_line::parse as line;
    use fs_format_commonmark_links::commands;
    let want = encode(&line(["--act", "fs:event.create?a=1&b=2"]).unwrap()).unwrap();
    let md = encode(
        &commands("[x](fs:event.create?a=1&b=2)").unwrap()[0]
            .command
            .clone()
            .unwrap(),
    )
    .unwrap();
    let html = encode(
        &parse(r#"<fs-object target="fs:event.create?a=1&amp;b=2" mode="act">x</fs-object>"#)
            .unwrap(),
    )
    .unwrap();
    assert_eq!(md, want);
    assert_eq!(html, want);
}

#[test]
fn the_bounds_hold() {
    let too_long = "a".repeat(DOCUMENT_MAX + 1);
    assert_eq!(
        elements(&too_long).unwrap_err().problem(),
        &Problem::TooLong
    );
    let big = format!(
        r#"<fs-object target="fs:event.create" label="{}">a</fs-object>"#,
        "a".repeat(ELEMENT_MAX)
    );
    assert_eq!(problem(&big), Problem::TooLong);
    let many = r#"<fs-object target="fs:event.list">a</fs-object>"#.repeat(FOUND_MAX + 1);
    assert_eq!(
        elements(&many).unwrap_err().problem(),
        &Problem::TooManyElements
    );
}

#[test]
fn a_hostile_text_is_read_within_a_small_bound() {
    // About 90,000 open tags that never close: each look is cut at the element bound and the count (FOUND_MAX looks)
    // stops it. The proof is the counted stop, not a wall-time limit.
    let hostile = "<fs-object ".repeat(DOCUMENT_MAX / 11);
    let error = elements(&hostile).unwrap_err();
    assert_eq!(error.problem(), &Problem::TooManyElements);
    // A tag that runs past the element bound is TooLong at once, not searched to the end of the text.
    let long_tag = format!("<fs-object target=\"{}", "a".repeat(DOCUMENT_MAX / 2));
    let found = elements(&long_tag).unwrap();
    assert_eq!(
        found[0].command.as_ref().unwrap_err().problem(),
        &Problem::TooLong
    );
}

#[test]
fn a_mixed_case_scheme_in_the_target_is_a_syntax_refusal() {
    for target in ["FS:event.create", "Fs:event.create", "fS:event.create"] {
        let text = format!("<fs-object target=\"{target}\">a</fs-object>");
        assert!(matches!(problem(&text), Problem::Target(_)), "{target}");
    }
}

#[test]
fn a_hostile_document_of_the_most_elements_is_read_within_the_counted_looks() {
    // The most elements, each as long as the bound allows without a close: at most FOUND_MAX looks of one element bound
    // each (counted work); the call must simply return.
    let one = format!(
        "<fs-object target=\"fs:event.list\" label=\"{}",
        "a".repeat(ELEMENT_MAX - 60)
    );
    let hostile = one.repeat(DOCUMENT_MAX / one.len());
    let _ = elements(&hostile);
}

#[test]
fn a_label_is_escaped_and_cut_to_show() {
    let a = elements("<fs-object target=\"fs:event.list\" label=\"\u{202E}gnp.exe\">a</fs-object>")
        .unwrap();
    assert_eq!(a[0].label, "\\u{202E}gnp.exe");
    let long = format!(
        "<fs-object target=\"fs:event.list\">{}</fs-object>",
        "a".repeat(5000)
    );
    assert_eq!(elements(&long).unwrap()[0].label.len(), 256);
}

#[test]
fn a_standard_name_gives_the_same_bytes_as_our_word() {
    let item =
        parse(r#"<fs-object target="fs:event.createItem" mode="act">go</fs-object>"#).unwrap();
    let word = parse(r#"<fs-object target="fs:event.create" mode="act">go</fs-object>"#).unwrap();
    assert_eq!(encode(&item).unwrap(), encode(&word).unwrap());
}
