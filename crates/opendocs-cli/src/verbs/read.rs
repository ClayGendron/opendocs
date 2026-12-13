//! `read` — the document's content, projected.
//!
//! Markdown is the default and the point of the verb: it is how agents
//! avoid round-tripping HTML (D-0006). `--as html` is the exact content
//! zone, byte for byte; `--as json` is the block tree with text.

use opendocs_core::Document;
use opendocs_core::doc::{Block, ZoneKind};
use opendocs_core::output::{CliError, Mode, Outcome, Render, Response, Style};
use serde::Serialize;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Projection {
    Markdown,
    Html,
    Json,
}

#[derive(Serialize)]
#[serde(untagged)]
pub enum Content {
    /// Markdown and HTML are a single string; under `--json` they land in
    /// the envelope's `data` as such.
    Text(String),
    Blocks(Vec<JsonBlock>),
}

#[derive(Serialize)]
pub struct JsonBlock {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub tag: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub classes: Vec<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alt: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub src: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<JsonBlock>,
}

pub fn run(file: &str, image_refs: bool, projection: Projection) -> Response<Content> {
    let result = super::load(file).and_then(|(mut doc, _)| {
        if image_refs {
            if projection != Projection::Markdown {
                return Err(CliError::usage(
                    "IMAGE_REFS",
                    "--image-refs requires Markdown",
                ));
            }
            // Change only the projection's attribute, never the source.
            for b in doc.blocks.iter().filter(|b| b.tag == "img") {
                let id =
                    b.id.as_deref()
                        .ok_or_else(|| CliError::new("INVALID_ID", "image has no id"))?;
                if let opendocs_core::scan::Token::Start { attrs, .. } = &mut doc.tokens[b.token] {
                    if let Some(attr) = attrs.iter_mut().find(|a| a.name == "src") {
                        attr.value = format!("odoc-image:{id}");
                    }
                }
            }
        }
        let content = match projection {
            Projection::Markdown => Content::Text(opendocs_core::markdown::to_markdown(&doc)),
            Projection::Html => Content::Text(html(&doc)?),
            Projection::Json => {
                Content::Blocks(doc.roots.iter().map(|&i| json_block(&doc, i)).collect())
            }
        };
        Ok(Outcome::new(content))
    });
    Response::from(result)
}

/// The content zone as stored, never re-serialized — so nothing the format
/// guarantees about byte stability is lost here.
///
/// The one alteration is framing: the single LF that separates
/// `<main id="odoc-content">` from the first block, and the one before
/// `</main>`, are dropped so the output starts and ends on content.
/// Interior bytes, including blank lines, are untouched.
fn html(doc: &Document) -> Result<String, CliError> {
    let zone = doc.zone(ZoneKind::Content).ok_or_else(|| {
        CliError::new(
            "NO_CONTENT_ZONE",
            "document has no <main id=\"odoc-content\"> zone",
        )
        .suggest("run `opendocs validate` to see which rules the file breaks")
    })?;
    let stored = zone.text(&doc.src);
    let body = stored.strip_prefix('\n').unwrap_or(stored);
    let body = body.strip_suffix('\n').unwrap_or(body);
    Ok(body.to_string())
}

fn json_block(doc: &Document, idx: usize) -> JsonBlock {
    let block: &Block = &doc.blocks[idx];
    let tok = &doc.tokens[block.token];
    JsonBlock {
        id: block.id.clone(),
        tag: block.tag.clone(),
        classes: block.classes.clone(),
        text: doc.block_text(block),
        alt: tok.attr("alt").map(|a| a.value.clone()),
        src: tok.attr("src").map(|a| a.value.clone()),
        children: block.children.iter().map(|&c| json_block(doc, c)).collect(),
    }
}

impl Render for Content {
    fn render(&self, _mode: Mode, _style: &Style) -> String {
        match self {
            // Identical in Plain and Rich: a projection has no decoration
            // to strip, so piping it changes nothing.
            Content::Text(s) => s.clone(),
            Content::Blocks(blocks) => {
                serde_json::to_string_pretty(blocks).unwrap_or_else(|e| format!("{e}"))
            }
        }
    }
}
