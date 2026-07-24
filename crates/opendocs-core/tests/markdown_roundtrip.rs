//! Holds the `read` projection to the dialect D-0006 declared.
//!
//! S-0002's acceptance criteria require that `read` output "parses under a
//! GFM parser and, for every v0.1 fixture, is also valid CommonMark". Golden
//! files pin bytes; they cannot tell you whether those bytes *mean* what the
//! document said. These tests re-parse the output and compare it back to the
//! source — the only check that catches an escaping bug, where the markdown
//! is well-formed but says something else.

use opendocs_core::{Document, markdown};
use pulldown_cmark::{Event, Options, Parser, Tag};
use std::path::{Path, PathBuf};

const VALID: [&str; 3] = ["web-minimal", "web-article", "doc-minimal"];

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec/fixtures")
}

fn gfm() -> Options {
    let mut o = Options::empty();
    o.insert(Options::ENABLE_TABLES);
    o.insert(Options::ENABLE_STRIKETHROUGH);
    o.insert(Options::ENABLE_TASKLISTS);
    o.insert(Options::ENABLE_FOOTNOTES);
    o
}

/// Visible text of rendered markdown, whitespace-normalized.
fn rendered_text(md: &str, options: Options) -> String {
    let mut out = String::new();
    for event in Parser::new_ext(md, options) {
        match event {
            Event::Text(t) | Event::Code(t) => out.push_str(&t),
            Event::SoftBreak | Event::HardBreak => out.push(' '),
            // Every block boundary separates words, code blocks included.
            Event::Start(
                Tag::Paragraph
                | Tag::Heading { .. }
                | Tag::Item
                | Tag::CodeBlock(_)
                | Tag::BlockQuote(_),
            ) => out.push(' '),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Text the document itself holds, in document order. Image `alt` counts:
/// it is content the projection emits, so dropping it here would let a lost
/// alt attribute slip past the comparison.
fn document_text(doc: &Document) -> String {
    let mut out = String::new();
    for block in &doc.blocks {
        let t = if block.tag == "img" {
            doc.tokens[block.token]
                .attr("alt")
                .map(|a| a.value.clone())
                .unwrap_or_default()
        } else {
            doc.block_text(block)
        };
        if !t.is_empty() {
            out.push(' ');
            out.push_str(&t);
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn counts(md: &str) -> (usize, usize, usize, usize, usize, usize) {
    let (mut h, mut item, mut code, mut quote, mut rule, mut img) = (0, 0, 0, 0, 0, 0);
    for event in Parser::new_ext(md, gfm()) {
        match event {
            Event::Start(Tag::Heading { .. }) => h += 1,
            Event::Start(Tag::Item) => item += 1,
            Event::Start(Tag::CodeBlock(_)) => code += 1,
            Event::Start(Tag::BlockQuote(_)) => quote += 1,
            Event::Start(Tag::Image { .. }) => img += 1,
            Event::Rule => rule += 1,
            _ => {}
        }
    }
    (h, item, code, quote, rule, img)
}

fn tag_count(doc: &Document, tags: &[&str]) -> usize {
    doc.blocks
        .iter()
        .filter(|b| tags.contains(&b.tag.as_str()))
        .count()
}

#[test]
fn fixture_output_is_valid_commonmark_and_gfm_alike() {
    // v0.1 emits only the CommonMark subset, so both parsers must agree.
    for name in VALID {
        let src = std::fs::read_to_string(fixtures_dir().join(format!("{name}.html")))
            .expect("fixture reads");
        let doc = Document::parse(src);
        let md = markdown::to_markdown(&doc);

        assert_eq!(
            rendered_text(&md, gfm()),
            rendered_text(&md, Options::empty()),
            "{name}: GFM and CommonMark must render the same text in v0.1"
        );
    }
}

#[test]
fn fixture_text_survives_the_round_trip() {
    for name in VALID {
        let src = std::fs::read_to_string(fixtures_dir().join(format!("{name}.html")))
            .expect("fixture reads");
        let doc = Document::parse(src);
        let md = markdown::to_markdown(&doc);

        assert_eq!(
            rendered_text(&md, gfm()),
            document_text(&doc),
            "{name}: `read` must not lose or add text"
        );
    }
}

#[test]
fn fixture_structure_survives_the_round_trip() {
    for name in VALID {
        let src = std::fs::read_to_string(fixtures_dir().join(format!("{name}.html")))
            .expect("fixture reads");
        let doc = Document::parse(src);
        let md = markdown::to_markdown(&doc);
        let (h, item, code, quote, rule, img) = counts(&md);

        assert_eq!(
            h,
            tag_count(&doc, &["h1", "h2", "h3", "h4", "h5", "h6"]),
            "{name}: headings"
        );
        assert_eq!(item, tag_count(&doc, &["li"]), "{name}: list items");
        assert_eq!(code, tag_count(&doc, &["pre"]), "{name}: code blocks");
        assert_eq!(
            quote,
            tag_count(&doc, &["blockquote"]),
            "{name}: block quotes"
        );
        assert_eq!(rule, tag_count(&doc, &["hr"]), "{name}: thematic breaks");
        assert_eq!(img, tag_count(&doc, &["img"]), "{name}: images");
    }
}

/// Text that would become markdown structure if it escaped unescaped. Each
/// case here was a real bug found in review.
#[test]
fn adversarial_text_never_becomes_structure() {
    let cases: [(&str, &str); 9] = [
        (
            "a heading marker after a hard break",
            "before<br># fake heading",
        ),
        ("a list marker after a hard break", "before<br>- fake item"),
        (
            "a quote marker after a hard break",
            "before<br>&gt; fake quote",
        ),
        ("a setext underline after a hard break", "before<br>==="),
        ("a tilde code fence", "~~~"),
        ("a backtick code fence", "```"),
        ("strikethrough markers", "~~not struck~~"),
        ("an entity that would decode", "&amp;lt;"),
        ("a leading heading marker", "# not a heading"),
    ];

    run_cases(&cases);
}

/// Adjacent inline spans, which concatenate into one ambiguous delimiter
/// run unless they are separated. The first review's round-trip suite
/// missed these because every fixture separates emphasis with text.
#[test]
fn adjacent_emphasis_does_not_merge_or_corrupt() {
    let cases: [(&str, &str); 6] = [
        ("two strongs", "<strong>a</strong><strong>b</strong>"),
        ("two ems", "<em>a</em><em>b</em>"),
        ("em then strong", "<em>a</em><strong>b</strong>"),
        ("strong then em", "<strong>a</strong><em>b</em>"),
        ("three in a row", "<em>a</em><em>b</em><em>c</em>"),
        (
            "nested then adjacent",
            "<strong><em>a</em></strong><em>b</em>",
        ),
    ];

    run_cases(&cases);
}

fn run_cases(cases: &[(&str, &str)]) {
    for (label, inner) in cases {
        let src = template(&format!(
            "<p data-odoc=\"aaaaaa\">{inner}</p>\n<p data-odoc=\"bbbbbb\">sentinel tail</p>"
        ));
        let doc = Document::parse(src);
        let md = markdown::to_markdown(&doc);

        let (h, item, code, quote, rule, _) = counts(&md);
        assert_eq!(
            (h, item, code, quote, rule),
            (0, 0, 0, 0, 0),
            "{label}: {inner:?} produced structure\n---\n{md}\n---"
        );
        assert_eq!(
            rendered_text(&md, gfm()),
            document_text(&doc),
            "{label}: {inner:?} changed the text\n---\n{md}\n---"
        );
        assert!(
            rendered_text(&md, gfm()).contains("sentinel tail"),
            "{label}: {inner:?} swallowed the following block\n---\n{md}\n---"
        );
    }
}

fn template(content: &str) -> String {
    let tpl =
        std::fs::read_to_string(fixtures_dir().join("web-minimal.html")).expect("template fixture");
    let start = tpl
        .find("<main id=\"odoc-content\">\n")
        .expect("content zone")
        + "<main id=\"odoc-content\">\n".len();
    let end = tpl.find("</main>").expect("content end");
    format!("{}{content}\n{}", &tpl[..start], &tpl[end..])
}
