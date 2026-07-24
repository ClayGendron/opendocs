//! `outline` — the block tree with stable ids, depth, and block kind.

use opendocs_core::Document;
use opendocs_core::doc::Block;
use opendocs_core::output::{Mode, Render, Response, Style};
use serde::Serialize;

#[derive(Serialize)]
pub struct Outline {
    pub file: String,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub doc_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    pub blocks: Vec<Node>,
}

#[derive(Serialize)]
pub struct Node {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub tag: String,
    pub depth: usize,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub text: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Node>,
}

pub fn run(file: &str) -> Response<Outline> {
    let loaded = super::load(file).map(|(doc, label)| {
        let outline = Outline {
            file: label,
            doc_type: doc.doc_type().map(|t| t.as_str().to_string()),
            title: doc.title(),
            blocks: doc.roots.iter().map(|&i| node(&doc, i)).collect(),
        };
        opendocs_core::output::Outcome::new(outline)
    });
    Response::from(loaded)
}

fn node(doc: &Document, idx: usize) -> Node {
    let block: &Block = &doc.blocks[idx];
    Node {
        id: block.id.clone(),
        tag: block.tag.clone(),
        depth: block.depth,
        text: doc.block_text(block),
        children: block.children.iter().map(|&c| node(doc, c)).collect(),
    }
}

impl Render for Outline {
    fn render(&self, mode: Mode, style: &Style) -> String {
        let mut out = String::new();
        for n in &self.blocks {
            push(n, mode, style, &mut out);
        }
        out
    }
}

fn push(node: &Node, mode: Mode, style: &Style, out: &mut String) {
    match mode {
        // Stable, line-oriented, tab-separated: id, depth, tag, text.
        // Field order never changes; this is what pipes and scripts parse.
        Mode::Plain => {
            out.push_str(&format!(
                "{}\t{}\t{}\t{}\n",
                node.id.as_deref().unwrap_or(""),
                node.depth,
                node.tag,
                node.text
            ));
        }
        _ => {
            let indent = "  ".repeat(node.depth);
            let label = format!("{indent}{}", node.tag);
            let summary = summarize(node);
            out.push_str(&format!(
                "{:<13}{}{}\n",
                label,
                style.dim(node.id.as_deref().unwrap_or("------")),
                if summary.is_empty() {
                    String::new()
                } else {
                    format!("  {summary}")
                }
            ));
        }
    }
    for child in &node.children {
        push(child, mode, style, out);
    }
}

/// Containers have no text of their own, so report what they hold instead.
fn summarize(node: &Node) -> String {
    if matches!(node.tag.as_str(), "ul" | "ol") {
        let n = node.children.len();
        return format!("({n} item{})", if n == 1 { "" } else { "s" });
    }
    truncate(&node.text, 56)
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let cut: String = s.chars().take(max).collect();
    let cut = cut.trim_end();
    format!("{cut}…")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(tag: &str, id: &str, depth: usize, text: &str, children: Vec<Node>) -> Node {
        Node {
            id: Some(id.to_string()),
            tag: tag.to_string(),
            depth,
            text: text.to_string(),
            children,
        }
    }

    fn outline(blocks: Vec<Node>) -> Outline {
        Outline {
            file: "f.html".into(),
            doc_type: Some("web".into()),
            title: None,
            blocks,
        }
    }

    /// Rich mode only ever runs on a TTY, so pipes cannot exercise it —
    /// these tests are the only coverage it gets.
    #[test]
    fn rich_indents_by_depth_and_shows_ids() {
        let out = outline(vec![node(
            "blockquote",
            "q9zf3b",
            0,
            "",
            vec![node(
                "p",
                "u2kr8d",
                1,
                "Vigorous writing is concise.",
                vec![],
            )],
        )])
        .render(Mode::Rich, &Style { color: false });

        assert_eq!(
            out,
            "blockquote   q9zf3b\n  p          u2kr8d  Vigorous writing is concise.\n"
        );
    }

    #[test]
    fn rich_summarizes_lists_by_item_count() {
        let out = outline(vec![node(
            "ul",
            "t3xs6m",
            0,
            "",
            vec![
                node("li", "k8pn1f", 1, "one", vec![]),
                node("li", "d2qj7r", 1, "two", vec![]),
            ],
        )])
        .render(Mode::Rich, &Style { color: false });

        assert!(
            out.starts_with("ul           t3xs6m  (2 items)\n"),
            "got: {out:?}"
        );
    }

    #[test]
    fn rich_truncates_long_text() {
        let long = "x".repeat(200);
        let out = outline(vec![node("p", "aaaaaa", 0, &long, vec![])])
            .render(Mode::Rich, &Style { color: false });
        assert!(out.ends_with("…\n"), "got: {out:?}");
        assert!(out.chars().count() < 100);
    }

    #[test]
    fn plain_is_tab_separated_and_uncolored() {
        let out = outline(vec![node("h1", "m3q7ka", 0, "Title", vec![])])
            .render(Mode::Plain, &Style { color: true });
        assert_eq!(out, "m3q7ka\t0\th1\tTitle\n");
    }

    #[test]
    fn blocks_without_ids_still_render() {
        let mut n = node("p", "aaaaaa", 0, "text", vec![]);
        n.id = None;
        let out = outline(vec![n]).render(Mode::Plain, &Style { color: false });
        assert_eq!(out, "\t0\tp\ttext\n");
    }
}
