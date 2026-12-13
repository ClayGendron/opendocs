//! The read-only document model: zones (§3) and the content-zone block
//! tree (§6). Built on `crate::scan`, so everything here keeps its byte
//! span and nothing about the source shape is normalized away.

use crate::manifest::Manifest;
use crate::scan::{self, Span, Token, is_void};
use std::ops::Range;

/// Block elements carry a `data-odoc` ID (ODOC-R007).
pub const BLOCK_ELEMENTS: &[&str] = &[
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "p",
    "ul",
    "ol",
    "li",
    "blockquote",
    "figure",
    "figcaption",
    "img",
    "hr",
    "pre",
];

/// Nesting depth beyond which no [`Block`] is ever created.
///
/// Not a format rule — `spec/format-v0.1.md` sets no limit, and a file
/// exceeding this is still conforming. It is a tool-side guard so that
/// pathological input fails as a reportable error instead of a stack
/// overflow. The v0.1 content model nests at most a few levels in practice
/// (`figure` → `img`, `ul` → `li` → `ul`), so 256 is far above real
/// documents and far below what recursion costs.
///
/// Enforced in [`Document::parse`] itself, at the one place blocks are
/// created — not at the CLI boundary. Every consumer that recurses over
/// the tree (the markdown projection, `outline`, serde serialization of
/// nested structures) is therefore bounded by construction; a tree deeper
/// than this cannot exist. Elements past the cap set
/// [`Document::depth_exceeded`], which tools report as an error.
pub const MAX_NESTING_DEPTH: usize = 256;

/// Inline elements never carry one.
pub const INLINE_ELEMENTS: &[&str] = &[
    "a", "br", "cite", "code", "em", "span", "strong", "sub", "sup",
];

pub fn is_block_element(name: &str) -> bool {
    BLOCK_ELEMENTS.contains(&name)
}

pub fn is_inline_element(name: &str) -> bool {
    INLINE_ELEMENTS.contains(&name)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZoneKind {
    Runtime,
    Theme,
    Manifest,
    AgentPrompt,
    Content,
}

impl ZoneKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Runtime => "runtime",
            Self::Theme => "theme",
            Self::Manifest => "manifest",
            Self::AgentPrompt => "agent-prompt",
            Self::Content => "content",
        }
    }

    /// The element name and `type` attribute ODOC-R002 demands.
    pub fn expected(self) -> (&'static str, Option<&'static str>) {
        match self {
            Self::Runtime => ("script", None),
            Self::Theme => ("style", None),
            Self::Manifest => ("script", Some("application/json")),
            Self::AgentPrompt => ("script", Some("text/llms")),
            Self::Content => ("main", None),
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Runtime => "odoc-runtime",
            Self::Theme => "odoc-theme",
            Self::Manifest => "odoc-manifest",
            Self::AgentPrompt => "odoc-agent-prompt",
            Self::Content => "odoc-content",
        }
    }

    /// Canonical order (ODOC-R002). Theme precedes manifest inside zone 2.
    pub const ORDER: [ZoneKind; 5] = [
        ZoneKind::Runtime,
        ZoneKind::Theme,
        ZoneKind::Manifest,
        ZoneKind::AgentPrompt,
        ZoneKind::Content,
    ];
}

#[derive(Debug, Clone)]
pub struct Zone {
    pub kind: ZoneKind,
    /// Index of the zone's start token.
    pub token: usize,
    /// Element name as actually written.
    pub element: String,
    /// `type` attribute as actually written.
    pub type_attr: Option<String>,
    /// Span of the whole element, open tag through end tag.
    pub span: Span,
    /// Span of the content between the tags.
    pub inner: Span,
}

impl Zone {
    pub fn text<'a>(&self, src: &'a str) -> &'a str {
        self.inner.slice(src)
    }
}

#[derive(Debug, Clone)]
pub struct Block {
    pub id: Option<String>,
    pub tag: String,
    pub classes: Vec<String>,
    /// Nesting depth within the content zone; top-level blocks are 0.
    pub depth: usize,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    /// Token index of the block's start tag.
    pub token: usize,
    /// Token indices strictly between the start and end tags.
    pub inner_tokens: Range<usize>,
    pub span: Span,
}

impl Block {
    /// Desktop selection and text mutation must agree about which blocks
    /// can be replaced without removing structure or child identities.
    pub fn editable_text(&self) -> bool {
        self.children.is_empty()
            && !is_void(&self.tag)
            && !matches!(
                self.tag.as_str(),
                "ul" | "ol" | "figure" | "blockquote" | "section"
            )
    }
}

/// A place where the source relies on HTML's implied-close rules, or
/// otherwise fails to nest explicitly. ODOC-R010's evidence.
#[derive(Debug, Clone)]
pub struct NestingIssue {
    pub kind: NestingKind,
    pub tag: String,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NestingKind {
    /// An end tag arrived for an ancestor while descendants were still open.
    ImpliedClose,
    /// An end tag with no matching open element.
    StrayEnd,
    /// A non-void element written in self-closing form.
    SelfClosedNonVoid,
}

/// An element found in the content zone, whitelist check included (ODOC-R015).
#[derive(Debug, Clone)]
pub struct ContentElement {
    pub name: String,
    pub token: usize,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Document {
    pub src: String,
    pub tokens: Vec<Token>,
    pub zones: Vec<Zone>,
    /// Manifest parse result: `Err` carries the JSON error message.
    pub manifest: Result<Manifest, String>,
    pub blocks: Vec<Block>,
    pub roots: Vec<usize>,
    pub nesting: Vec<NestingIssue>,
    /// Every element inside the content zone, in document order.
    pub content_elements: Vec<ContentElement>,
    /// True when a block element sat deeper than [`MAX_NESTING_DEPTH`].
    /// No block was created for it (or anything beneath it), so the tree
    /// is incomplete — tools must refuse the document rather than emit
    /// output derived from a truncated model.
    pub depth_exceeded: bool,
}

impl Document {
    pub fn parse(src: impl Into<String>) -> Self {
        let src = src.into();
        let tokens = scan::scan(&src);
        let zones = locate_zones(&src, &tokens);
        let manifest = match zones.iter().find(|z| z.kind == ZoneKind::Manifest) {
            Some(z) => Manifest::parse(z.text(&src)).map_err(|e| e.to_string()),
            None => Err("no manifest zone".to_string()),
        };
        let mut doc = Document {
            src,
            tokens,
            zones,
            manifest,
            blocks: Vec::new(),
            roots: Vec::new(),
            nesting: Vec::new(),
            content_elements: Vec::new(),
            depth_exceeded: false,
        };
        doc.build_content();
        doc
    }

    pub fn zone(&self, kind: ZoneKind) -> Option<&Zone> {
        self.zones.iter().find(|z| z.kind == kind)
    }

    /// Deepest block nesting in the content zone. Never exceeds
    /// [`MAX_NESTING_DEPTH`] — [`Document::parse`] refuses to build deeper
    /// (see [`Document::depth_exceeded`]), so recursive walkers need no
    /// check of their own.
    pub fn max_depth(&self) -> usize {
        self.blocks.iter().map(|b| b.depth).max().unwrap_or(0)
    }

    pub fn doc_type(&self) -> Option<crate::manifest::DocType> {
        self.manifest.as_ref().ok()?.doc_type()
    }

    pub fn title(&self) -> Option<String> {
        let idx = self
            .tokens
            .iter()
            .position(|t| t.start_name() == Some("title"))?;
        match self.tokens.get(idx + 1) {
            Some(Token::Text { span }) => Some(
                scan::decode_entities(span.slice(&self.src))
                    .trim()
                    .to_string(),
            ),
            _ => None,
        }
    }

    /// Text of a block's own inline content, with descendant blocks skipped.
    pub fn block_text(&self, block: &Block) -> String {
        if self.book() {
            return self.tokens[block.token]
                .attr("data-odoc-tab")
                .map(|a| a.value.clone())
                .unwrap_or_default();
        }
        let mut out = String::new();
        self.walk_inline(block, &mut |t| match t {
            Token::Text { span } => {
                out.push_str(&scan::decode_entities(span.slice(&self.src)));
            }
            // A `<br>` is a line break, so it separates words. Without this
            // `one<br>two` reads back as `onetwo`.
            Token::Start { name, .. } if name == "br" => out.push(' '),
            _ => {}
        });
        normalize_ws(&out)
    }

    /// Visit the tokens of a block's own inline content in order, skipping
    /// any spans owned by child blocks (they are rendered separately).
    pub fn walk_inline(&self, block: &Block, f: &mut impl FnMut(&Token)) {
        let child_spans: Vec<Span> = block
            .children
            .iter()
            .map(|&c| self.blocks[c].span)
            .collect();
        for i in block.inner_tokens.clone() {
            let tok = &self.tokens[i];
            let span = tok.span();
            if child_spans
                .iter()
                .any(|c| span.start >= c.start && span.end <= c.end)
            {
                continue;
            }
            f(tok);
        }
    }

    fn build_content(&mut self) {
        let Some(content) = self.zone(ZoneKind::Content).cloned() else {
            return;
        };
        // Token range strictly inside `<main id="odoc-content">…</main>`.
        let start = content.token + 1;
        let end = self
            .tokens
            .iter()
            .position(|t| {
                matches!(t, Token::End { name, span } if name == "main" && span.start >= content.inner.end)
            })
            .unwrap_or(self.tokens.len());

        let mut stack: Vec<usize> = Vec::new();
        // Elements that are open but are not blocks (inline elements and
        // anything off-whitelist); tracked so end tags pair correctly.
        let mut open_names: Vec<(String, usize, bool)> = Vec::new();

        for i in start..end {
            match self.tokens[i].clone() {
                Token::Start {
                    name,
                    attrs,
                    self_closing,
                    span,
                    ..
                } => {
                    self.content_elements.push(ContentElement {
                        name: name.clone(),
                        token: i,
                        span,
                    });

                    if !is_void(&name) && self_closing {
                        self.nesting.push(NestingIssue {
                            kind: NestingKind::SelfClosedNonVoid,
                            tag: name.clone(),
                            span,
                        });
                    }

                    if self.block_tag(&name) && stack.len() > MAX_NESTING_DEPTH {
                        // Past the cap no block is created — a deeper tree
                        // must be unconstructible, or every recursive
                        // consumer would need its own guard (the CSS
                        // scanner crash showed how that goes). The element
                        // still pairs with its end tag below.
                        self.depth_exceeded = true;
                        if !is_void(&name) {
                            open_names.push((name, i, false));
                        }
                    } else if self.block_tag(&name) {
                        let parent = stack.last().copied();
                        let depth = stack.len();
                        let idx = self.blocks.len();
                        let id = attrs
                            .iter()
                            .find(|a| a.name == "data-odoc")
                            .map(|a| a.value.clone());
                        let classes = attrs
                            .iter()
                            .find(|a| a.name == "class")
                            .map(|a| a.value.split_whitespace().map(str::to_string).collect())
                            .unwrap_or_default();
                        self.blocks.push(Block {
                            id,
                            tag: name.clone(),
                            classes,
                            depth,
                            parent,
                            children: Vec::new(),
                            token: i,
                            inner_tokens: i + 1..i + 1,
                            span,
                        });
                        match parent {
                            Some(p) => self.blocks[p].children.push(idx),
                            None => self.roots.push(idx),
                        }
                        // Void blocks (img, hr) never open a scope.
                        if !is_void(&name) {
                            stack.push(idx);
                            open_names.push((name, i, true));
                        }
                    } else if !is_void(&name) && !self_closing {
                        open_names.push((name, i, false));
                    }
                }
                Token::End { name, span } => {
                    let Some(at) = open_names.iter().rposition(|(n, _, _)| *n == name) else {
                        self.nesting.push(NestingIssue {
                            kind: NestingKind::StrayEnd,
                            tag: name,
                            span,
                        });
                        continue;
                    };
                    // Anything still open above the match was closed
                    // implicitly — precisely what ODOC-R010 forbids. Close
                    // them here too: leaving an implicitly-closed block on
                    // `stack` would misparent everything that follows, so
                    // an already-invalid document would also get a wrong
                    // tree from `outline`.
                    let implied: Vec<(String, usize, bool)> = open_names.drain(at + 1..).collect();
                    for (unclosed, tok, was_block) in implied.into_iter().rev() {
                        self.nesting.push(NestingIssue {
                            kind: NestingKind::ImpliedClose,
                            tag: unclosed,
                            span: self.tokens[tok].span(),
                        });
                        if was_block {
                            let idx = stack.pop().expect("block stack matches open_names");
                            self.blocks[idx].inner_tokens = tok + 1..i;
                            self.blocks[idx].span =
                                Span::new(self.tokens[tok].span().start, span.start);
                        }
                    }
                    let (_, open_tok, is_block) = open_names.pop().expect("match exists");
                    if is_block {
                        let idx = stack.pop().expect("block stack matches open_names");
                        self.blocks[idx].inner_tokens = open_tok + 1..i;
                        self.blocks[idx].span =
                            Span::new(self.tokens[open_tok].span().start, span.end);
                    }
                }
                _ => {}
            }
        }

        // Whatever is still open when `</main>` arrives was closed by it.
        for (unclosed, tok, is_block) in open_names.into_iter().rev() {
            self.nesting.push(NestingIssue {
                kind: NestingKind::ImpliedClose,
                tag: unclosed,
                span: self.tokens[tok].span(),
            });
            if is_block {
                let idx = stack.pop().expect("block stack matches open_names");
                self.blocks[idx].inner_tokens = tok + 1..end;
                self.blocks[idx].span = Span::new(self.tokens[tok].span().start, content.inner.end);
            }
        }
    }
}

fn locate_zones(src: &str, tokens: &[Token]) -> Vec<Zone> {
    let mut zones = Vec::new();
    for (i, tok) in tokens.iter().enumerate() {
        let Token::Start { name, attrs, .. } = tok else {
            continue;
        };
        let Some(id) = attrs.iter().find(|a| a.name == "id") else {
            continue;
        };
        // Identify by id, not by element name: a zone written with the
        // wrong element is still that zone, and ODOC-R002 needs to say so
        // rather than report the zone as missing.
        let Some(kind) = ZoneKind::ORDER.iter().copied().find(|k| k.id() == id.value) else {
            continue;
        };
        if zones.iter().any(|z: &Zone| z.kind == kind) {
            continue; // ODOC-R002 "at most once"; the duplicate is reported there.
        }
        let inner = zone_inner(src, tokens, i, name);
        zones.push(Zone {
            kind,
            token: i,
            element: name.clone(),
            type_attr: attrs
                .iter()
                .find(|a| a.name == "type")
                .map(|a| a.value.clone()),
            span: Span::new(tok.span().start, inner.end),
            inner,
        });
    }
    zones
}

fn zone_inner(src: &str, tokens: &[Token], start: usize, name: &str) -> Span {
    let open_end = tokens[start].span().end;
    // Raw-text zones hand us their body as a single token.
    if let Some(Token::RawText { span }) = tokens.get(start + 1) {
        return *span;
    }
    let mut depth = 0usize;
    for tok in &tokens[start + 1..] {
        match tok {
            Token::Start { name: n, .. } if n == name => depth += 1,
            Token::End { name: n, span } if n == name => {
                if depth == 0 {
                    return Span::new(open_end, span.start);
                }
                depth -= 1;
            }
            _ => {}
        }
    }
    Span::new(open_end, src.len())
}

/// Collapse runs of whitespace to single spaces and trim — the shape text
/// takes once HTML has rendered it.
pub fn normalize_ws(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut space = false;
    for c in s.chars() {
        if c.is_whitespace() {
            space = !out.is_empty();
        } else {
            if space {
                out.push(' ');
                space = false;
            }
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: &str = include_str!("../../../spec/fixtures/web-minimal.html");

    #[test]
    fn finds_all_web_type_zones_in_order() {
        let doc = Document::parse(MIN);
        let kinds: Vec<ZoneKind> = doc.zones.iter().map(|z| z.kind).collect();
        assert_eq!(
            kinds,
            vec![
                ZoneKind::Theme,
                ZoneKind::Manifest,
                ZoneKind::AgentPrompt,
                ZoneKind::Content
            ]
        );
        assert!(doc.zone(ZoneKind::Runtime).is_none());
    }

    #[test]
    fn parses_the_manifest_island() {
        let doc = Document::parse(MIN);
        let m = doc.manifest.as_ref().expect("manifest parses");
        assert_eq!(m.doc_type(), Some(crate::manifest::DocType::Web));
        assert_eq!(m.format(), Some("opendocs/0.1"));
    }

    #[test]
    fn builds_the_block_tree() {
        let doc = Document::parse(MIN);
        assert_eq!(doc.blocks.len(), 1);
        assert_eq!(doc.blocks[0].tag, "p");
        assert_eq!(doc.blocks[0].id.as_deref(), Some("a7k2mq"));
        assert_eq!(doc.blocks[0].depth, 0);
        assert!(
            doc.block_text(&doc.blocks[0])
                .starts_with("Hello, opendocs.")
        );
        assert!(doc.nesting.is_empty());
    }

    #[test]
    fn title_comes_from_the_shell() {
        assert_eq!(
            Document::parse(MIN).title().as_deref(),
            Some("Minimal opendocs web file")
        );
    }

    #[test]
    fn implied_close_is_recorded_not_repaired() {
        let src = MIN.replace("id.</p>\n</main>", "id.\n</main>");
        let doc = Document::parse(&src);
        assert!(
            doc.nesting
                .iter()
                .any(|n| n.kind == NestingKind::ImpliedClose && n.tag == "p")
        );
    }

    /// The depth cap is a parse-time invariant, not a caller obligation:
    /// past MAX_NESTING_DEPTH no block exists, so recursive consumers are
    /// bounded by construction even when nobody checks anything.
    #[test]
    fn depth_cap_makes_deep_trees_unconstructible() {
        let deep = format!(
            "{}<p data-odoc=\"zzzzzz\">bottom</p>{}",
            "<blockquote data-odoc=\"aaaaaa\">".repeat(MAX_NESTING_DEPTH + 50),
            "</blockquote>".repeat(MAX_NESTING_DEPTH + 50),
        );
        let src = MIN.replace(
            "<p data-odoc=\"a7k2mq\">Hello, opendocs. This is the smallest valid web-type file: no runtime zone, a minimal theme, a manifest, an agent prompt, and one content block with a stable id.</p>",
            &deep,
        );
        let doc = Document::parse(src);

        assert!(doc.depth_exceeded);
        assert!(doc.max_depth() <= MAX_NESTING_DEPTH);
        // The recursive consumers must survive the deepest tree that can
        // exist — this call is the point of the invariant.
        let _ = crate::markdown::to_markdown(&doc);
    }

    #[test]
    fn depth_at_the_cap_is_still_accepted() {
        let deep = format!(
            "{}<p data-odoc=\"zzzzzz\">bottom</p>{}",
            "<blockquote data-odoc=\"aaaaaa\">".repeat(MAX_NESTING_DEPTH),
            "</blockquote>".repeat(MAX_NESTING_DEPTH),
        );
        let src = MIN.replace(
            "<p data-odoc=\"a7k2mq\">Hello, opendocs. This is the smallest valid web-type file: no runtime zone, a minimal theme, a manifest, an agent prompt, and one content block with a stable id.</p>",
            &deep,
        );
        let doc = Document::parse(src);

        assert!(!doc.depth_exceeded);
        assert_eq!(doc.max_depth(), MAX_NESTING_DEPTH);
    }

    #[test]
    fn nested_blocks_get_depth_and_parentage() {
        let src = MIN.replace(
            "<p data-odoc=\"a7k2mq\">Hello, opendocs.",
            "<ul data-odoc=\"aaaaaa\"><li data-odoc=\"bbbbbb\">one</li></ul>\n<p data-odoc=\"a7k2mq\">Hello, opendocs.",
        );
        let doc = Document::parse(&src);
        let ul = doc.blocks.iter().find(|b| b.tag == "ul").expect("ul");
        let li = doc.blocks.iter().find(|b| b.tag == "li").expect("li");
        assert_eq!(ul.depth, 0);
        assert_eq!(li.depth, 1);
        assert_eq!(doc.blocks[li.parent.expect("parent")].tag, "ul");
        assert_eq!(doc.block_text(li), "one");
        // The `ul`'s own text excludes its child block's text.
        assert_eq!(doc.block_text(ul), "");
    }
}
