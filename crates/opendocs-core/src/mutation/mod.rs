//! Validated transactions. The scanner owns identity and ancestry. Only
//! lol_html rewrites the content of an existing document (D-0010).
mod storage;
use crate::{
    Document, Severity,
    doc::{Block, ZoneKind},
    manifest::FORMAT_V01,
    output::{CliError, Warning},
    scan::is_void,
    validate::{is_valid_id, validate},
};
use lol_html::{RewriteStrSettings, element, html_content::ContentType, rewrite_str};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
pub use storage::{Options, save};

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "op", rename_all = "lowercase", deny_unknown_fields)]
pub enum Op {
    Insert {
        before: Option<String>,
        after: Option<String>,
        tag: String,
        text: String,
    },
    Edit {
        id: String,
        text: String,
    },
    Remove {
        id: String,
    },
    Move {
        id: String,
        before: Option<String>,
        after: Option<String>,
    },
    Restyle {
        id: String,
        token: String,
    },
}
pub enum Change {
    Create { paged: bool, title: String },
    Batch(Vec<Op>),
}

#[derive(Serialize)]
pub struct Receipt {
    /// One id per operation, in order. Create returns the initial heading.
    pub ids: Vec<String>,
    #[serde(skip)]
    pub document: String,
}
type Result<T> = std::result::Result<T, CliError>;

fn mint(used: &mut HashSet<String>) -> Result<String> {
    for _ in 0..64 {
        let mut bytes = [0u8; 6];
        getrandom::fill(&mut bytes).map_err(|e| CliError::new("RANDOM", e.to_string()))?;
        // 252 = 7 * 36. Reject the partial bucket to avoid modulo bias.
        if bytes.iter().any(|&b| b >= 252) {
            continue;
        }
        let id: String = bytes
            .iter()
            .map(|b| b"0123456789abcdefghijklmnopqrstuvwxyz"[(b % 36) as usize] as char)
            .collect();
        if used.insert(id.clone()) {
            return Ok(id);
        }
    }
    Err(CliError::new(
        "ID_EXHAUSTED",
        "could not mint a unique block id",
    ))
}

fn escape(s: &str) -> Result<String> {
    if s.contains('\0') {
        return Err(CliError::new("INVALID_TEXT", "NUL is not HTML text"));
    }
    Ok(s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;"))
}

fn create(paged: bool, title: &str, id: &str) -> Result<String> {
    if title.trim().is_empty() {
        return Err(CliError::usage("EMPTY_TITLE", "provide a nonempty title"));
    }
    let template = if paged {
        include_str!("../../../../spec/fixtures/doc-minimal.html")
    } else {
        include_str!("../../../../spec/fixtures/web-minimal.html")
    };
    let doc = Document::parse(template);
    let title = escape(title)?;
    let mut src = doc.src.clone();
    let main = doc.zone(ZoneKind::Content).unwrap().inner;
    src.replace_range(
        main.start..main.end,
        &format!("\n<h1 data-odoc=\"{id}\">{title}</h1>\n"),
    );
    let theme = doc.zone(ZoneKind::Theme).unwrap().inner;
    let m = doc.zone(ZoneKind::Manifest).unwrap().inner;
    let mut manifest = doc.manifest.unwrap().value;
    manifest["styles"] = serde_json::json!({"odoc-lead":{},"odoc-note":{}});
    src.replace_range(
        m.start..m.end,
        &format!("\n{}\n", crate::manifest::canonical_json(&manifest)),
    );
    src.insert_str(
        theme.end,
        ".odoc-lead { font-size: 1.2em; }\n.odoc-note { color: #475569; }\n",
    );
    let start = src.find("<title>").unwrap() + 7;
    src.replace_range(start..src.find("</title>").unwrap(), &title);
    Ok(src)
}

pub fn check(doc: &Document) -> Result<Vec<Warning>> {
    if doc.depth_exceeded {
        return Err(CliError::new(
            "NESTING_TOO_DEEP",
            "content exceeds the tool depth limit",
        ));
    }
    let mut warnings = vec![];
    for f in validate(doc) {
        if f.severity == Severity::Error || f.code.starts_with("UNSUPPORTED_") {
            return Err(CliError::new(f.code, f.message)
                .suggest("run opendocs validate and use a supported web or doc file"));
        }
        warnings.push(Warning::new(f.code, f.message));
    }
    if doc.manifest.as_ref().ok().and_then(|m| m.format()) != Some(FORMAT_V01) {
        return Err(CliError::new(
            "UNSUPPORTED_VERSION",
            "expected opendocs/0.1",
        ));
    }
    Ok(warnings)
}

fn block<'a>(doc: &'a Document, id: &str) -> Result<&'a Block> {
    if !is_valid_id(id) {
        return Err(CliError::usage(
            "INVALID_ID",
            "expected one six-character stable block id",
        ));
    }
    doc.blocks
        .iter()
        .find(|b| b.id.as_deref() == Some(id))
        .ok_or_else(|| {
            CliError::new("BLOCK_NOT_FOUND", format!("no block {id}"))
                .suggest("run opendocs outline FILE")
        })
}
fn position<'a>(before: &'a Option<String>, after: &'a Option<String>) -> Result<(&'a str, bool)> {
    match (before, after) {
        (Some(id), None) => Ok((id, true)),
        (None, Some(id)) => Ok((id, false)),
        _ => Err(CliError::usage(
            "POSITION",
            "provide exactly one of before or after",
        )),
    }
}

fn preflight(doc: &Document, ops: &[Op]) -> Result<()> {
    if !(1..=256).contains(&ops.len()) {
        return Err(CliError::usage("BATCH_SIZE", "supply 1 to 256 operations"));
    }
    let mut targets = HashSet::new();
    for op in ops {
        match op {
            Op::Insert { before, after, .. } => {
                targets.insert(position(before, after)?.0);
            }
            Op::Move { id, before, after } => {
                targets.insert(id);
                targets.insert(position(before, after)?.0);
            }
            Op::Edit { id, .. } | Op::Remove { id } | Op::Restyle { id, .. } => {
                targets.insert(id);
            }
        }
    }
    for &id in &targets {
        let mut parent = block(doc, id)?.parent;
        while let Some(i) = parent {
            let ancestor = &doc.blocks[i];
            if ancestor.id.as_deref().is_some_and(|p| targets.contains(p)) {
                return Err(CliError::new(
                    "ODOC-R016",
                    format!("nested batch target {id}"),
                ));
            }
            parent = ancestor.parent;
        }
    }
    Ok(())
}

enum Action<'a> {
    Replace(String),
    Remove,
    Place(String, bool),
    Style(&'a str),
}
fn rewrite(doc: &Document, id: &str, action: Action<'_>) -> Result<String> {
    let selector = format!("main#odoc-content [data-odoc=\"{id}\"]");
    let mut hits = 0;
    let result = rewrite_str(
        &doc.src,
        RewriteStrSettings {
            element_content_handlers: vec![element!(&selector, |el| {
                hits += 1;
                match &action {
                    Action::Replace(s) => el.set_inner_content(s, ContentType::Html),
                    Action::Remove => el.remove(),
                    Action::Place(s, true) => el.before(s, ContentType::Html),
                    Action::Place(s, false) => el.after(s, ContentType::Html),
                    Action::Style(token) => el.set_attribute("class", token)?,
                }
                Ok(())
            })],
            ..Default::default()
        },
    )
    .map_err(|e| CliError::new("REWRITE", e.to_string()))?;
    if hits != 1 {
        return Err(CliError::new(
            "TARGET_MISMATCH",
            "rewriter did not match exactly one block",
        ));
    }
    Ok(result)
}

fn place(doc: &Document, anchor: &str, before: bool, tag: &str, html: &str) -> Result<String> {
    let sibling = block(doc, anchor)?;
    let parent = sibling.parent.map(|i| doc.blocks[i].tag.as_str());
    let allowed = match parent {
        Some("ul" | "ol") => tag == "li",
        Some("figure") => matches!(tag, "img" | "figcaption"),
        Some("blockquote") | None => !matches!(tag, "li" | "figcaption"),
        _ => false,
    };
    if !allowed {
        return Err(CliError::new(
            "INVALID_PARENT",
            "block cannot be placed in this container",
        ));
    }
    let s = if before {
        format!("{html}\n")
    } else {
        format!("\n{html}")
    };
    rewrite(doc, anchor, Action::Place(s, before))
}

fn apply(doc: &Document, op: Op, used: &mut HashSet<String>) -> Result<(String, String)> {
    match op {
        Op::Edit { id, text } => {
            let b = block(doc, &id)?;
            if !b.children.is_empty()
                || is_void(&b.tag)
                || matches!(b.tag.as_str(), "ul" | "ol" | "figure" | "blockquote")
            {
                return Err(CliError::new(
                    "NOT_TEXT",
                    "edit a leaf text block to preserve child ids",
                ));
            }
            Ok((rewrite(doc, &id, Action::Replace(escape(&text)?))?, id))
        }
        Op::Remove { id } => {
            block(doc, &id)?;
            Ok((rewrite(doc, &id, Action::Remove)?, id))
        }
        Op::Restyle { id, token } => {
            block(doc, &id)?;
            let valid = doc.manifest.as_ref().unwrap().style_tokens();
            if !valid.contains(&token) {
                return Err(
                    CliError::new("UNKNOWN_STYLE", "choose a registered token").valid_values(valid)
                );
            }
            Ok((rewrite(doc, &id, Action::Style(&token))?, id))
        }
        Op::Insert {
            before,
            after,
            tag,
            text,
        } => {
            let (anchor, first) = position(&before, &after)?;
            if !matches!(
                tag.as_str(),
                "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "p" | "pre" | "li" | "figcaption" | "hr"
            ) {
                return Err(CliError::usage(
                    "INVALID_TAG",
                    "expected a text block or hr",
                ));
            }
            let id = mint(used)?;
            let mut html = format!("<{tag} data-odoc=\"{id}\">");
            if tag != "hr" {
                html += &format!("{}</{tag}>", escape(&text)?)
            } else if !text.is_empty() {
                return Err(CliError::usage("INVALID_TEXT", "hr cannot carry text"));
            }
            Ok((place(doc, anchor, first, &tag, &html)?, id))
        }
        Op::Move { id, before, after } => {
            let (anchor, first) = position(&before, &after)?;
            let b = block(doc, &id)?;
            let html = b.span.slice(&doc.src);
            let rest = Document::parse(rewrite(doc, &id, Action::Remove)?);
            Ok((place(&rest, anchor, first, &b.tag, html)?, id))
        }
    }
}

pub fn transform(source: String, change: Change) -> Result<(Receipt, Vec<Warning>)> {
    let mut used = HashSet::new();
    let mut ids = Vec::new();
    let mut doc;
    let mut warnings;
    match change {
        Change::Create { paged, title } => {
            let id = mint(&mut used)?;
            doc = Document::parse(create(paged, &title, &id)?);
            ids.push(id);
            warnings = check(&doc)?;
        }
        Change::Batch(ops) => {
            doc = Document::parse(source);
            warnings = check(&doc)?;
            preflight(&doc, &ops)?;
            used.extend(doc.blocks.iter().filter_map(|b| b.id.clone()));
            for op in ops {
                let (next, id) = apply(&doc, op, &mut used)?;
                let candidate = Document::parse(next);
                warnings = check(&candidate)?;
                for zone in [
                    ZoneKind::Theme,
                    ZoneKind::Runtime,
                    ZoneKind::AgentPrompt,
                    ZoneKind::Manifest,
                ] {
                    if doc.zone(zone).map(|z| z.span.slice(&doc.src))
                        != candidate.zone(zone).map(|z| z.span.slice(&candidate.src))
                    {
                        return Err(CliError::new("PROTECTED_ZONE", "protected bytes changed"));
                    }
                }
                doc = candidate;
                ids.push(id);
            }
        }
    }
    Ok((
        Receipt {
            ids,
            document: doc.src,
        },
        warnings,
    ))
}
