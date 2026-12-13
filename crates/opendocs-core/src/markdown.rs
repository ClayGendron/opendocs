//! The markdown projection behind `read`.
//!
//! Dialect is GitHub Flavored Markdown (D-0006). v0.1 emits only the
//! CommonMark subset of GFM, because the §6 content model has no construct
//! that needs a GFM-only feature — tables are deferred (§7 of the format
//! spec), and sheets keep their data in a JSON island. When tables land,
//! they extend this projection; the declared dialect does not change.
//!
//! The projection is deliberately hand-rolled over the block model rather
//! than delegated to a markdown crate: the content model is small, and
//! `read` is the answer to HTML's token overhead, so its output has to be
//! exact rather than merely plausible.

use crate::doc::{Block, Document};
use crate::scan::{Token, decode_entities};

/// Project the whole content zone to GFM.
pub fn to_markdown(doc: &Document) -> String {
    if doc.book()
        && let Ok(tabs) = crate::sheet::parse(doc)
    {
        let parts: Vec<_> = tabs
            .iter()
            .map(|t| {
                format!(
                    "## {}\n\n{}",
                    t.name,
                    fenced(&t.csv().replace("\r\n", "\n"))
                )
            })
            .collect();
        return parts.join("\n\n") + "\n";
    }
    let mut parts: Vec<String> = Vec::new();
    for &root in &doc.roots {
        let rendered = render_block(doc, root);
        if !rendered.is_empty() {
            parts.push(rendered);
        }
    }
    let mut out = parts.join("\n\n");
    if !out.is_empty() {
        out.push('\n');
    }
    out
}

fn render_block(doc: &Document, idx: usize) -> String {
    let block = &doc.blocks[idx];
    match block.tag.as_str() {
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
            let level = block.tag[1..].parse::<usize>().unwrap_or(1);
            let text = inline(doc, block);
            format!("{} {text}", "#".repeat(level))
        }
        "p" | "figcaption" => escape_line_start(&inline(doc, block)),
        "hr" => "---".to_string(),
        "pre" => fenced(&raw_text(doc, block)),
        "section" => render_children(doc, block),
        "aside" => format!("**Speaker notes** {}", inline(doc, block)),
        "img" => image(doc, block),
        "ul" | "ol" => list(doc, idx),
        "blockquote" => {
            let inner = render_children(doc, block);
            inner
                .lines()
                .map(|l| {
                    if l.is_empty() {
                        ">".to_string()
                    } else {
                        format!("> {l}")
                    }
                })
                .collect::<Vec<_>>()
                .join("\n")
        }
        // `figure` has no markdown equivalent; its children stand alone,
        // which is the honest lossy projection (`--as html` stays exact).
        "figure" => render_children(doc, block),
        _ => escape_line_start(&inline(doc, block)),
    }
}

fn render_children(doc: &Document, block: &Block) -> String {
    block
        .children
        .iter()
        .map(|&c| render_block(doc, c))
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn list(doc: &Document, idx: usize) -> String {
    let block = &doc.blocks[idx];
    let ordered = block.tag == "ol";
    let mut out: Vec<String> = Vec::new();

    for (n, &child) in block.children.iter().enumerate() {
        let li = &doc.blocks[child];
        let marker = if ordered {
            format!("{}. ", n + 1)
        } else {
            "- ".to_string()
        };
        let pad = " ".repeat(marker.len());

        let mut body = escape_line_start(&inline(doc, li));
        let nested = render_children(doc, li);
        if !nested.is_empty() {
            if body.is_empty() {
                body = nested;
            } else {
                body.push_str("\n\n");
                body.push_str(&nested);
            }
        }

        let mut lines = body.lines();
        let first = lines.next().unwrap_or("");
        let mut item = format!("{marker}{first}");
        for line in lines {
            item.push('\n');
            if line.is_empty() {
                continue;
            }
            item.push_str(&pad);
            item.push_str(line);
        }
        out.push(item);
    }

    out.join("\n")
}

fn image(doc: &Document, block: &Block) -> String {
    let tok = &doc.tokens[block.token];
    let alt = tok.attr("alt").map(|a| a.value.clone()).unwrap_or_default();
    let src = tok.attr("src").map(|a| a.value.clone()).unwrap_or_default();
    format!("![{}]({})", escape_text(&alt), escape_url(&src))
}

/// Verbatim inner text of a `pre`: whitespace is significant, so this is
/// the one place the projection must not collapse it.
fn raw_text(doc: &Document, block: &Block) -> String {
    let mut out = String::new();
    doc.walk_inline(block, &mut |tok| {
        if let Token::Text { span } = tok {
            out.push_str(&decode_entities(span.slice(&doc.src)));
        }
    });
    out.trim_matches('\n').to_string()
}

fn fenced(body: &str) -> String {
    // Fence must be longer than the longest backtick run inside.
    let longest = body.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(longest.max(2) + 1);
    format!("{fence}\n{body}\n{fence}")
}

/// Render a block's own inline content, descendant blocks excluded.
fn inline(doc: &Document, block: &Block) -> String {
    // Each frame is (element name, buffer). The root frame collects the
    // finished string.
    let mut stack: Vec<(String, String)> = vec![(String::new(), String::new())];
    let mut hrefs: Vec<Option<String>> = vec![None];

    doc.walk_inline(block, &mut |tok| match tok {
        Token::Text { span } => {
            let raw = decode_entities(span.slice(&doc.src));
            let in_code = stack.iter().any(|(n, _)| n == "code");
            let text = if in_code { raw } else { escape_text(&raw) };
            stack.last_mut().expect("root frame").1.push_str(&text);
        }
        Token::Start { name, attrs, .. } => {
            if name == "br" {
                // CommonMark/GFM hard break; a backslash survives editors
                // that trim trailing whitespace.
                stack.last_mut().expect("root frame").1.push_str("\\\n");
                return;
            }
            hrefs.push(
                attrs
                    .iter()
                    .find(|a| a.name == "href")
                    .map(|a| a.value.clone()),
            );
            stack.push((name.clone(), String::new()));
        }
        Token::End { name, .. } => {
            if name == "br" || stack.len() < 2 {
                return;
            }
            if &stack.last().expect("checked len").0 != name {
                return; // mismatched nesting is ODOC-R010's problem, not ours
            }
            let (tag, body) = stack.pop().expect("checked len");
            let href = hrefs.pop().flatten();
            let wrapped = wrap_inline(&tag, &body, href.as_deref());
            push_inline(&mut stack.last_mut().expect("root frame").1, &wrapped);
        }
        _ => {}
    });

    // Unclosed inline elements: flush their buffers rather than lose text.
    while stack.len() > 1 {
        let (tag, body) = stack.pop().expect("len > 1");
        let href = hrefs.pop().flatten();
        let wrapped = wrap_inline(&tag, &body, href.as_deref());
        push_inline(&mut stack.last_mut().expect("root frame").1, &wrapped);
    }

    collapse_ws(&stack.pop().expect("root frame").1)
}

/// Append a wrapped inline span, keeping adjacent emphasis runs apart.
///
/// `<strong>a</strong><strong>b</strong>` naively concatenates to
/// `**a****b**`, whose middle `****` is one delimiter run — CommonMark
/// re-reads it as the literal text `a****b`, so both the words and the
/// structure change. An empty HTML comment is the standard separator: it
/// renders as nothing and breaks the run.
fn push_inline(buf: &mut String, chunk: &str) {
    let delimiter = |c: char| matches!(c, '*' | '_' | '~');
    let ends_escaped = {
        let mut chars = buf.chars().rev();
        chars.next();
        chars.next() == Some('\\')
    };
    if let (Some(last), Some(first)) = (buf.chars().last(), chunk.chars().next())
        && delimiter(last)
        && delimiter(first)
        && !ends_escaped
    {
        buf.push_str("<!---->");
    }
    buf.push_str(chunk);
}

fn wrap_inline(tag: &str, body: &str, href: Option<&str>) -> String {
    if body.trim().is_empty() && tag != "a" {
        return body.to_string();
    }
    match tag {
        "em" => format!("*{body}*"),
        "strong" => format!("**{body}**"),
        "code" => {
            let longest = body.split(|c| c != '`').map(str::len).max().unwrap_or(0);
            let fence = "`".repeat(longest + 1);
            let pad = if body.starts_with('`') || body.ends_with('`') {
                " "
            } else {
                ""
            };
            format!("{fence}{pad}{body}{pad}{fence}")
        }
        "a" => match href {
            Some(url) => format!("[{body}]({})", escape_url(url)),
            None => body.to_string(),
        },
        // `cite`, `span`, `sub`, `sup` have no GFM equivalent. Emitting the
        // text plainly keeps `read` lossless in words even where it is
        // lossy in semantics.
        _ => body.to_string(),
    }
}

/// Escape the characters that would otherwise create markdown structure.
/// Deliberately minimal — over-escaping makes `read` unpleasant to read,
/// which is the verb's whole purpose.
fn escape_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(c) = rest.chars().next() {
        let len = c.len_utf8();
        match c {
            // `~` matters twice over: `~~` is GFM strikethrough and `~~~`
            // is a code fence that would swallow every block after it.
            '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '~' => {
                out.push('\\');
                out.push(c);
            }
            // Only escape `&` where it would be read back as an entity.
            // Escaping every `&` would litter ordinary prose ("Strunk &
            // White") for no gain; escaping none lets source text that
            // *renders* as `&lt;` re-parse as `<`, silently changing the
            // document's words.
            '&' if looks_like_entity(rest) => out.push_str("\\&"),
            c => out.push(c),
        }
        rest = &rest[len..];
    }
    out
}

/// Does `s` begin with something a GFM parser would decode as an entity?
fn looks_like_entity(s: &str) -> bool {
    let Some(body) = s.strip_prefix('&') else {
        return false;
    };
    let Some(end) = body.find(';') else {
        return false;
    };
    let name = &body[..end];
    if name.is_empty() {
        return false;
    }
    match name.strip_prefix('#') {
        // Numeric reference: `&#39;` / `&#x27;`.
        Some(num) => match num.strip_prefix(['x', 'X']) {
            Some(hex) => !hex.is_empty() && hex.bytes().all(|b| b.is_ascii_hexdigit()),
            None => num.bytes().all(|b| b.is_ascii_digit()),
        },
        // Named reference: letters and digits only.
        None => name.bytes().all(|b| b.is_ascii_alphanumeric()),
    }
}

fn escape_url(s: &str) -> String {
    if s.contains(' ') || s.contains('(') || s.contains(')') {
        format!("<{}>", s.replace('>', "%3E"))
    } else {
        s.to_string()
    }
}

/// Escape the leading characters that would turn a line into a heading,
/// list item, quote, or setext underline.
///
/// Applied to **every** line, not just the first: a `<br>` emits a hard
/// break, so the text after it starts a fresh line where `# `, `- ` or
/// `===` would be read as structure just the same.
fn escape_line_start(s: &str) -> String {
    s.split('\n')
        .map(escape_one_line_start)
        .collect::<Vec<_>>()
        .join("\n")
}

fn escape_one_line_start(line: &str) -> String {
    // A hard break leaves a trailing `\` on the previous line; the marker
    // itself is not content.
    let (body, prefix) = match line.strip_prefix('\\') {
        Some(rest) if line.starts_with("\\ ") || rest.is_empty() => (rest, "\\"),
        _ => (line, ""),
    };
    let trimmed = body.trim_start();
    let indent = &body[..body.len() - trimmed.len()];

    let Some(first) = trimmed.chars().next() else {
        return line.to_string();
    };
    if matches!(first, '#' | '>' | '-' | '+' | '=' | '~' | '_') {
        return format!("{prefix}{indent}\\{trimmed}");
    }
    // `1.` / `1)` at the start would begin an ordered list.
    let digits: String = trimmed.chars().take_while(char::is_ascii_digit).collect();
    if !digits.is_empty() && trimmed[digits.len()..].starts_with(['.', ')']) {
        return format!("{prefix}{indent}{digits}\\{}", &trimmed[digits.len()..]);
    }
    line.to_string()
}

/// Collapse whitespace runs the way HTML rendering does, then trim.
fn collapse_ws(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut pending = false;
    for c in s.chars() {
        if c == '\n' && out.ends_with('\\') {
            // Preserve the hard break emitted for <br>.
            out.push('\n');
            pending = false;
            continue;
        }
        if c.is_whitespace() {
            pending = !out.is_empty();
        } else {
            if pending && !out.ends_with('\n') {
                out.push(' ');
            }
            pending = false;
            out.push(c);
        }
    }
    out.trim_end().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn md(content: &str) -> String {
        let src = include_str!("../../../spec/fixtures/web-minimal.html").replace(
            "<p data-odoc=\"a7k2mq\">Hello, opendocs. This is the smallest valid web-type file: no runtime zone, a minimal theme, a manifest, an agent prompt, and one content block with a stable id.</p>",
            content,
        );
        to_markdown(&Document::parse(src))
    }

    #[test]
    fn headings_use_atx() {
        assert_eq!(md("<h2 data-odoc=\"aaaaaa\">Title</h2>"), "## Title\n");
    }

    #[test]
    fn emphasis_and_links() {
        assert_eq!(
            md(
                r#"<p data-odoc="aaaaaa">a <em>b</em> <strong>c</strong> <a href="https://x.dev">d</a></p>"#
            ),
            "a *b* **c** [d](https://x.dev)\n"
        );
    }

    #[test]
    fn code_spans_are_not_escaped_inside() {
        assert_eq!(
            md(r#"<p data-odoc="aaaaaa">use <code>a_b*c</code> here</p>"#),
            "use `a_b*c` here\n"
        );
    }

    #[test]
    fn text_outside_code_is_escaped() {
        assert_eq!(
            md(r#"<p data-odoc="aaaaaa">a * b _ c [d]</p>"#),
            "a \\* b \\_ c \\[d\\]\n"
        );
    }

    #[test]
    fn unordered_and_ordered_lists() {
        assert_eq!(
            md(
                r#"<ul data-odoc="aaaaaa"><li data-odoc="bbbbbb">one</li><li data-odoc="cccccc">two</li></ul>"#
            ),
            "- one\n- two\n"
        );
        assert_eq!(
            md(
                r#"<ol data-odoc="aaaaaa"><li data-odoc="bbbbbb">one</li><li data-odoc="cccccc">two</li></ol>"#
            ),
            "1. one\n2. two\n"
        );
    }

    #[test]
    fn nested_lists_indent_under_their_item() {
        let out = md(
            r#"<ul data-odoc="aaaaaa"><li data-odoc="bbbbbb">one<ul data-odoc="cccccc"><li data-odoc="dddddd">deep</li></ul></li></ul>"#,
        );
        assert_eq!(out, "- one\n\n  - deep\n");
    }

    #[test]
    fn blockquotes_prefix_every_line() {
        assert_eq!(
            md(
                r#"<blockquote data-odoc="aaaaaa"><p data-odoc="bbbbbb">one</p><p data-odoc="cccccc">two</p></blockquote>"#
            ),
            "> one\n>\n> two\n"
        );
    }

    #[test]
    fn pre_keeps_whitespace_verbatim() {
        assert_eq!(
            md("<pre data-odoc=\"aaaaaa\">a   b\n  c</pre>"),
            "```\na   b\n  c\n```\n"
        );
    }

    #[test]
    fn images_carry_alt_and_src() {
        assert_eq!(
            md(r#"<img data-odoc="aaaaaa" alt="A cat" src="data:image/png;base64,AAA">"#),
            "![A cat](data:image/png;base64,AAA)\n"
        );
    }

    #[test]
    fn hr_becomes_a_thematic_break() {
        assert_eq!(md("<hr data-odoc=\"aaaaaa\">"), "---\n");
    }

    #[test]
    fn leading_markdown_characters_are_escaped() {
        assert_eq!(
            md(r#"<p data-odoc="aaaaaa">- not a list</p>"#),
            "\\- not a list\n"
        );
        assert_eq!(
            md(r#"<p data-odoc="aaaaaa">1. not a list</p>"#),
            "1\\. not a list\n"
        );
    }

    #[test]
    fn br_becomes_a_hard_break() {
        assert_eq!(
            md(r#"<p data-odoc="aaaaaa">one<br>two</p>"#),
            "one\\\ntwo\n"
        );
    }
}
