//! The ODOC-R rule table from `spec/format-v0.1.md` §8.
//!
//! Table-driven on purpose: [`RULES`] carries the same IDs, statements and
//! repairability the spec publishes, so the spec and this code share one
//! vocabulary and a rule can never drift into meaning something else.
//!
//! Each rule owns a disjoint slice of the document. That is a hard
//! requirement, not tidiness: corpus cases (`spec/corpus/`, D-0009)
//! assert their expected-findings sets exhaustively, so a rule firing
//! outside its slice is a test failure, not noise. Where two rules
//! could both fire on the same markup
//! (a `<style>` in the content zone is both "not in the whitelist" and
//! "no style elements"), ownership is assigned once, here, and the other
//! rule steps aside.

use crate::budget;
use crate::doc::{Document, NestingKind, Zone, ZoneKind, is_inline_element};
use crate::manifest;
use crate::scan::{Quote, Token, is_void, line_col};
use base64::Engine as _;
use sha2::{Digest, Sha256};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Repair {
    /// `repair` can fix it mechanically.
    Yes,
    Partial,
    /// Report-only — fixing needs judgment.
    No,
    /// Operation rule: constrains editing tools, not files at rest.
    NotApplicable,
}

pub struct Rule {
    pub id: &'static str,
    pub statement: &'static str,
    pub repair: Repair,
    /// Operation rules have no file-at-rest check and no fixture.
    pub op_rule: bool,
}

/// §8, verbatim in intent. Order is the spec's order.
pub const RULES: &[Rule] = &[
    Rule {
        id: "ODOC-R001",
        statement: "Document shell exactly as §2",
        repair: Repair::Partial,
        op_rule: false,
    },
    Rule {
        id: "ODOC-R002",
        statement: "Zones in fixed order with exact identity markup",
        repair: Repair::No,
        op_rule: false,
    },
    Rule {
        id: "ODOC-R003",
        statement: "Runtime present iff type requires it",
        repair: Repair::Yes,
        op_rule: false,
    },
    Rule {
        id: "ODOC-R004",
        statement: "Runtime hash matches content; runtime read-only",
        repair: Repair::Yes,
        op_rule: false,
    },
    Rule {
        id: "ODOC-R005",
        statement: "Manifest valid against §5 schema",
        repair: Repair::No,
        op_rule: false,
    },
    Rule {
        id: "ODOC-R006",
        statement: "Theme selectors: :root, #odoc-content …, .odoc-* only",
        repair: Repair::No,
        op_rule: false,
    },
    Rule {
        id: "ODOC-R007",
        statement: "Every block element carries data-odoc on its open tag; inline elements carry none",
        repair: Repair::Yes,
        op_rule: false,
    },
    Rule {
        id: "ODOC-R008",
        statement: "data-odoc value is exactly 6 chars of [a-z0-9]",
        repair: Repair::Yes,
        op_rule: false,
    },
    Rule {
        id: "ODOC-R009",
        statement: "data-odoc values unique per document — hard error",
        repair: Repair::Yes,
        op_rule: false,
    },
    Rule {
        id: "ODOC-R010",
        statement: "Every non-void content-zone element has an explicit end tag",
        repair: Repair::Yes,
        op_rule: false,
    },
    Rule {
        id: "ODOC-R011",
        statement: "All attribute values double-quoted; no stray junk inside tags",
        repair: Repair::Yes,
        op_rule: false,
    },
    Rule {
        id: "ODOC-R012",
        statement: "No style attributes, <style>, <script>, or presentational markup in the content zone",
        repair: Repair::No,
        op_rule: false,
    },
    Rule {
        id: "ODOC-R013",
        statement: "JSON islands in canonical serialization with < escaping (§7)",
        repair: Repair::Yes,
        op_rule: false,
    },
    Rule {
        id: "ODOC-R014",
        statement: "Void elements written with no end tag and no trailing /",
        repair: Repair::Yes,
        op_rule: false,
    },
    Rule {
        id: "ODOC-R015",
        statement: "Content-zone elements only from the §6 whitelist",
        repair: Repair::No,
        op_rule: false,
    },
    Rule {
        id: "ODOC-R016",
        statement: "A batch must reject any op whose target is nested inside another op's edit/remove/replace target",
        repair: Repair::NotApplicable,
        op_rule: true,
    },
    Rule {
        id: "ODOC-R017",
        statement: "In a file declaring opendocs/0.1, every manifest key is one §5 defines, at every schema level",
        repair: Repair::No,
        op_rule: false,
    },
];

pub fn rule(id: &str) -> Option<&'static Rule> {
    RULES.iter().find(|r| r.id == id)
}

/// The advisory-code vocabulary (§8's diagnostic-namespaces paragraph):
/// unprefixed codes for findings that are not conformance rules. Tools MAY
/// extend this without a spec change — but every code emitted must be
/// listed here, so the namespace tests and the corpus linter have one
/// owner to consume instead of hand-copied lists that rot.
pub const ADVISORIES: &[&str] = &["BUDGET", "UNSUPPORTED_TYPE", "UNSUPPORTED_VERSION"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Warning,
    Error,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Finding {
    /// The ODOC-R rule id for conformance findings. Advisories that are not
    /// rules (budget tripwires, unsupported types) use a non-`ODOC-` code, so
    /// nothing ever invents an id in the spec's published namespace —
    /// §1 says a rule id "never changes meaning once published".
    pub code: &'static str,
    pub severity: Severity,
    pub message: String,
    pub line: usize,
    pub col: usize,
}

/// Run every document-state rule. Findings come back in document order
/// within each rule, and in rule order overall.
pub fn validate(doc: &Document) -> Vec<Finding> {
    let mut f = Findings {
        doc,
        out: Vec::new(),
        last_pos: None,
    };

    f.r001_shell();
    f.r002_zones();
    f.r003_runtime_presence();
    f.r004_runtime_pinning();
    f.r005_manifest_schema();
    f.r006_theme_selectors();
    f.r007_r008_r009_ids();
    f.r010_explicit_end_tags();
    f.r011_attribute_form();
    f.r012_content_zone_purity();
    f.r013_island_serialization();
    f.r014_void_form();
    f.r015_content_whitelist();
    f.budget_warnings();
    f.unsupported_type_warning();

    f.out
}

pub fn has_errors(findings: &[Finding]) -> bool {
    findings.iter().any(|f| f.severity == Severity::Error)
}

struct Findings<'a> {
    doc: &'a Document,
    out: Vec<Finding>,
    /// Last offset → (line, col), so co-located findings (every manifest
    /// finding anchors at the zone start) don't rescan the whole prefix
    /// per finding — K findings behind an M-byte prefix was O(K×M).
    last_pos: Option<(usize, usize, usize)>,
}

impl Findings<'_> {
    fn push(&mut self, code: &'static str, severity: Severity, at: usize, message: String) {
        let (line, col) = match self.last_pos {
            Some((last_at, line, col)) if last_at == at => (line, col),
            _ => line_col(&self.doc.src, at),
        };
        self.last_pos = Some((at, line, col));
        self.out.push(Finding {
            code,
            severity,
            message,
            line,
            col,
        });
    }

    fn error(&mut self, code: &'static str, at: usize, message: impl Into<String>) {
        self.push(code, Severity::Error, at, message.into());
    }

    fn warn(&mut self, code: &'static str, at: usize, message: impl Into<String>) {
        self.push(code, Severity::Warning, at, message.into());
    }

    fn src(&self) -> &str {
        &self.doc.src
    }

    /// Byte range between an element's start tag and its end tag.
    fn element_range(&self, name: &str) -> Option<(usize, usize)> {
        let start = self
            .doc
            .tokens
            .iter()
            .find(|t| t.start_name() == Some(name))?
            .span();
        let end = self.doc.tokens.iter().find_map(|t| match t {
            Token::End { name: n, span } if n == name && span.start >= start.end => {
                Some(span.start)
            }
            _ => None,
        })?;
        Some((start.end, end))
    }

    // ---- ODOC-R001 ------------------------------------------------------

    fn r001_shell(&mut self) {
        let cr = self.src().find('\r');
        let bad_doctype = !self.src().starts_with("<!doctype html>");

        if let Some(cr) = cr {
            self.error("ODOC-R001", cr, "file must use LF newlines; found CR");
        }
        if bad_doctype {
            self.error(
                "ODOC-R001",
                0,
                "file must start with lowercase `<!doctype html>`",
            );
        }

        for (name, needs_lang) in [("html", true), ("head", false), ("body", false)] {
            let start = self
                .doc
                .tokens
                .iter()
                .find(|t| t.start_name() == Some(name));
            let Some(start) = start else {
                self.error("ODOC-R001", 0, format!("missing explicit <{name}> element"));
                continue;
            };
            if needs_lang && start.attr("lang").is_none_or(|a| a.value.is_empty()) {
                self.error(
                    "ODOC-R001",
                    start.span().start,
                    "<html> must carry a non-empty lang attribute",
                );
            }
            let has_end = self
                .doc
                .tokens
                .iter()
                .any(|t| matches!(t, Token::End { name: n, .. } if n == name));
            if !has_end {
                self.error(
                    "ODOC-R001",
                    start.span().start,
                    format!("<{name}> must have an explicit end tag"),
                );
            }
        }

        self.r001_head_preamble();
        self.r001_no_rogue_elements();
    }

    /// §2 shows the shell exactly: `<head>` holds the preamble and the
    /// zones, `<body>` holds the content zone and nothing else (§3.5).
    ///
    /// Checking only the zones leaves everything *between* them invisible,
    /// which is how a `<script>` sitting after `</main>` validated clean —
    /// in a web-type file, which D-0001 says carries no script at all.
    fn r001_no_rogue_elements(&mut self) {
        let zone_ids: Vec<&str> = ZoneKind::ORDER.iter().map(|k| k.id()).collect();
        let mut findings = Vec::new();

        if let Some(head) = self
            .doc
            .tokens
            .iter()
            .position(|t| t.start_name() == Some("head"))
        {
            for child in self.direct_children(head, "head") {
                let tok = &self.doc.tokens[child];
                let name = tok.start_name().unwrap_or_default();
                let is_zone = tok
                    .attr("id")
                    .is_some_and(|a| zone_ids.contains(&a.value.as_str()));
                if !is_zone && !matches!(name, "meta" | "title") {
                    findings.push((
                        tok.span().start,
                        format!("<{name}> is not part of the §2 head: only the charset and viewport metas, the title, and the zones belong there"),
                    ));
                }
            }
        }

        if let Some(body) = self
            .doc
            .tokens
            .iter()
            .position(|t| t.start_name() == Some("body"))
        {
            for child in self.direct_children(body, "body") {
                let tok = &self.doc.tokens[child];
                let name = tok.start_name().unwrap_or_default();
                // A *zone* in the wrong place is ODOC-R002's containment
                // finding, not a rogue element. This rule owns only things
                // that are no zone at all.
                let is_zone = tok
                    .attr("id")
                    .is_some_and(|a| zone_ids.contains(&a.value.as_str()));
                if !is_zone {
                    findings.push((
                        tok.span().start,
                        format!(
                            "<{name}> is in <body> outside the content zone; \
                             <main id=\"odoc-content\"> is the only zone in the body"
                        ),
                    ));
                }
            }
        }

        for (at, msg) in findings {
            self.error("ODOC-R001", at, msg);
        }
    }

    /// Token indices of an element's direct element children.
    fn direct_children(&self, parent: usize, parent_name: &str) -> Vec<usize> {
        let mut out = Vec::new();
        let mut depth = 0usize;
        for (i, token) in self.doc.tokens.iter().enumerate().skip(parent + 1) {
            match token {
                Token::Start {
                    name, self_closing, ..
                } => {
                    if depth == 0 {
                        out.push(i);
                    }
                    if !is_void(name) && !self_closing {
                        depth += 1;
                    }
                }
                Token::End { name, .. } => {
                    if depth == 0 && name == parent_name {
                        break;
                    }
                    depth = depth.saturating_sub(1);
                }
                _ => {}
            }
        }
        out
    }

    /// `<head>` must begin with charset, viewport, then a non-empty title,
    /// in that order, before the zones.
    fn r001_head_preamble(&mut self) {
        let Some(head) = self
            .doc
            .tokens
            .iter()
            .position(|t| t.start_name() == Some("head"))
        else {
            return;
        };

        let preamble: Vec<&Token> = self.doc.tokens[head + 1..]
            .iter()
            .filter(|t| t.start_name().is_some())
            .take(3)
            .collect();

        let ok_charset = preamble.first().is_some_and(|t| {
            t.start_name() == Some("meta")
                && t.attr("charset")
                    .is_some_and(|a| a.value.eq_ignore_ascii_case("utf-8"))
        });
        let ok_viewport = preamble.get(1).is_some_and(|t| {
            t.start_name() == Some("meta") && t.attr("name").is_some_and(|a| a.value == "viewport")
        });
        let ok_title = preamble
            .get(2)
            .is_some_and(|t| t.start_name() == Some("title"));

        let at = self.doc.tokens[head].span().start;
        if !ok_charset {
            self.error(
                "ODOC-R001",
                at,
                "<head> must begin with <meta charset=\"utf-8\">",
            );
        } else if !ok_viewport {
            self.error(
                "ODOC-R001",
                at,
                "<head> must have the viewport meta immediately after the charset meta",
            );
        } else if !ok_title {
            self.error(
                "ODOC-R001",
                at,
                "<head> must have <title> immediately after the viewport meta",
            );
        } else if self.doc.title().is_none_or(|t| t.is_empty()) {
            self.error("ODOC-R001", at, "<title> must be non-empty");
        }
    }

    // ---- ODOC-R002 ------------------------------------------------------

    fn r002_zones(&mut self) {
        // "each at most once" — counted over the raw tags, since the zone
        // locator keeps only the first of any duplicate.
        let mut seen: HashMap<&str, usize> = HashMap::new();
        for tok in &self.doc.tokens {
            let Some(id) = tok.attr("id") else { continue };
            if let Some(kind) = ZoneKind::ORDER.iter().find(|k| k.id() == id.value) {
                let count = seen.entry(kind.id()).or_insert(0);
                *count += 1;
                if *count == 2 {
                    self.error(
                        "ODOC-R002",
                        tok.span().start,
                        format!("zone `{}` appears more than once", kind.id()),
                    );
                }
            }
        }

        for kind in [
            ZoneKind::Theme,
            ZoneKind::Manifest,
            ZoneKind::AgentPrompt,
            ZoneKind::Content,
        ] {
            if self.doc.zone(kind).is_none() {
                self.error(
                    "ODOC-R002",
                    0,
                    format!("missing required {} zone (#{})", kind.label(), kind.id()),
                );
            }
        }

        // Identity: element name and `type` attribute exactly as specified.
        for zone in &self.doc.zones {
            let (element, type_attr) = zone.kind.expected();
            if zone.element != element {
                self.error(
                    "ODOC-R002",
                    zone.span.start,
                    format!(
                        "{} zone must be a <{element}> element, found <{}>",
                        zone.kind.label(),
                        zone.element
                    ),
                );
            }
            if zone.type_attr.as_deref() != type_attr {
                self.error(
                    "ODOC-R002",
                    zone.span.start,
                    match type_attr {
                        Some(t) => format!(
                            "{} zone must carry type=\"{t}\", found {:?}",
                            zone.kind.label(),
                            zone.type_attr.as_deref().unwrap_or("(none)")
                        ),
                        None => {
                            format!("{} zone must not carry a type attribute", zone.kind.label())
                        }
                    },
                );
            }
        }

        // Containment. §2's skeleton puts zones 1–3 in <head> and §3.5 makes
        // the content zone "the only zone in <body>". Order alone does not
        // catch a file with every zone moved into the body: the sequence is
        // still canonical, and the document still renders.
        let head = self.element_range("head");
        let body = self.element_range("body");
        let mut misplaced = Vec::new();
        for zone in &self.doc.zones {
            let (want, label) = if zone.kind == ZoneKind::Content {
                (body, "<body>")
            } else {
                (head, "<head>")
            };
            if let Some((start, end)) = want
                && !(zone.span.start >= start && zone.span.start < end)
            {
                misplaced.push((
                    zone.span.start,
                    format!("{} zone must sit inside {label}", zone.kind.label()),
                ));
            }
        }
        for (at, msg) in misplaced {
            self.error("ODOC-R002", at, msg);
        }

        // Order: the zones present must be a subsequence of the canonical
        // order.
        let found: Vec<ZoneKind> = self.doc.zones.iter().map(|z| z.kind).collect();
        let mut canonical = ZoneKind::ORDER.iter();
        let mut misplaced = None;
        for kind in &found {
            if !canonical.any(|k| k == kind) {
                misplaced = Some(*kind);
                break;
            }
        }
        if let Some(kind) = misplaced {
            let at = self.doc.zone(kind).map_or(0, |z| z.span.start);
            self.error(
                "ODOC-R002",
                at,
                format!(
                    "zones must appear in the order {}; {} zone is out of order",
                    ZoneKind::ORDER
                        .iter()
                        .map(|k| k.label())
                        .collect::<Vec<_>>()
                        .join(" → "),
                    kind.label()
                ),
            );
        }
    }

    // ---- ODOC-R003 ------------------------------------------------------

    fn r003_runtime_presence(&mut self) {
        // An unparseable or out-of-enum type is ODOC-R005's finding; without a
        // known type there is no "iff" to check, and reporting one here
        // would double-report the same corruption.
        let Some(doc_type) = self.doc.doc_type() else {
            return;
        };
        let present = self.doc.zone(ZoneKind::Runtime).is_some();
        match (doc_type.requires_runtime(), present) {
            (true, false) => self.error(
                "ODOC-R003",
                0,
                format!(
                    "type \"{}\" requires the runtime zone, which is absent",
                    doc_type.as_str()
                ),
            ),
            (false, true) => {
                let at = self.doc.zone(ZoneKind::Runtime).map_or(0, |z| z.span.start);
                self.error(
                    "ODOC-R003",
                    at,
                    "web-type documents are pageless and must not carry a runtime zone",
                );
            }
            _ => {}
        }
    }

    // ---- ODOC-R004 ------------------------------------------------------

    fn r004_runtime_pinning(&mut self) {
        let Some(zone) = self.doc.zone(ZoneKind::Runtime).cloned() else {
            return;
        };
        let tok = &self.doc.tokens[zone.token];
        let at = zone.span.start;

        match tok.attr("data-odoc-version") {
            None => self.error("ODOC-R004", at, "runtime must carry data-odoc-version"),
            Some(a) if !is_semver(&a.value) => {
                let v = a.value.clone();
                self.error(
                    "ODOC-R004",
                    at,
                    format!("data-odoc-version must be a semver string, found {v:?}"),
                );
            }
            Some(_) => {}
        }

        let body = zone.text(self.src()).to_string();
        if body.contains("</script") {
            let off = zone.inner.start + body.find("</script").expect("just matched");
            self.error(
                "ODOC-R004",
                off,
                "runtime must not contain the byte sequence `</script`",
            );
        }

        let Some(stored) = tok.attr("data-odoc-hash").map(|a| a.value.clone()) else {
            self.error("ODOC-R004", at, "runtime must carry data-odoc-hash");
            return;
        };
        let actual = runtime_hash(&body);
        if stored != actual {
            self.error(
                "ODOC-R004",
                at,
                format!(
                    "data-odoc-hash is {stored:?} but the runtime content hashes to {actual:?}"
                ),
            );
        }
    }

    // ---- ODOC-R005 ------------------------------------------------------

    fn r005_manifest_schema(&mut self) {
        let Some(zone) = self.doc.zone(ZoneKind::Manifest).cloned() else {
            return; // absence is ODOC-R002's finding
        };
        match &self.doc.manifest {
            Err(msg) => {
                // A raw `</script>` inside a JSON string ends the element
                // early, so the parser sees truncated (invalid) JSON — but
                // the author's actual mistake is ODOC-R013's (an unescaped
                // `<`), and its repair advice is the one that fixes the
                // file. Signature of that truncation, as distinct from
                // plain malformed JSON: the island text stops inside a
                // string, and the spilled remainder sits as junk after the
                // close tag. (Owner call, 2026-07-24: ODOC-R013 owns this.)
                if self.island_truncated_by_close_tag(&zone) {
                    self.error(
                        "ODOC-R013",
                        zone.inner.end,
                        "island is cut short by an unescaped `<` — a `</script>` inside a \
                         string ends the element early; escape `<` as \\u003C",
                    );
                    return;
                }
                let msg = msg.clone();
                self.error(
                    "ODOC-R005",
                    zone.span.start,
                    format!("manifest is not valid JSON: {msg}"),
                );
            }
            Ok(m) => {
                // §5/§12 (D-0009): a file declaring a version this tool does
                // not implement gets the advisory instead of version-scoped
                // checks — we cannot know that version's key table or schema.
                if let Some(v) = m.declares_other_version() {
                    self.warn(
                        "UNSUPPORTED_VERSION",
                        zone.span.start,
                        format!(
                            "file declares \"{v}\" but this tool implements \"{}\"; \
                             §5 schema detail and ODOC-R017 checks are suppressed \
                             for other versions (§12 append-only contract)",
                            manifest::FORMAT_V01
                        ),
                    );
                    return;
                }
                let errs = manifest::schema_errors(&m.value);
                for e in errs {
                    self.error("ODOC-R005", zone.span.start, e);
                }
                // ODOC-R017 (D-0009): closed world for the declared version —
                // and only when the file actually declares v0.1, exactly as
                // §8's rule row states. A missing or malformed `format` is
                // ODOC-R005's finding alone; the file has claimed no version
                // whose key table could be closed.
                if m.format() == Some(manifest::FORMAT_V01) {
                    for e in manifest::unknown_key_errors(&m.value) {
                        self.error("ODOC-R017", zone.span.start, e);
                    }
                }
            }
        }
    }

    /// Both truncation signals, so a merely-forgotten closing quote (which
    /// also leaves the island "inside a string") still reports ODOC-R005:
    /// a real `</script>` truncation additionally spills the rest of the
    /// island as junk right after the close tag, where a well-formed
    /// document has only whitespace before the next element.
    fn island_truncated_by_close_tag(&self, zone: &Zone) -> bool {
        let raw = zone.text(self.src());
        let mut in_string = false;
        let mut escaped = false;
        for b in raw.bytes() {
            match b {
                _ if escaped => escaped = false,
                b'\\' if in_string => escaped = true,
                b'"' => in_string = !in_string,
                _ => {}
            }
        }
        if !in_string {
            return false;
        }
        let after = &self.src()[zone.inner.end..];
        match after.find('>') {
            Some(gt) => {
                let rest = after[gt + 1..].trim_start();
                !rest.is_empty() && !rest.starts_with('<')
            }
            None => false,
        }
    }

    // ---- ODOC-R006 ------------------------------------------------------

    fn r006_theme_selectors(&mut self) {
        let Some(zone) = self.doc.zone(ZoneKind::Theme).cloned() else {
            return;
        };
        let css = zone.text(self.src());
        for item in scan_css(css) {
            let at = zone.inner.start + item.offset;
            match item.kind {
                CssItem::AtRule(name) => {
                    if !matches!(name.as_str(), "page" | "media") {
                        self.error(
                            "ODOC-R006",
                            at,
                            format!(
                                "@{name} is not permitted in the theme zone (only @page and @media)"
                            ),
                        );
                    }
                }
                CssItem::Selector(sel) => {
                    if !is_permitted_selector(&sel) {
                        self.error(
                            "ODOC-R006",
                            at,
                            format!(
                                "selector {sel:?} is not permitted; use :root, #odoc-content …, or .odoc-* classes"
                            ),
                        );
                    }
                }
            }
        }
    }

    // ---- ODOC-R007 / ODOC-R008 / ODOC-R009 ----------------------------------

    fn r007_r008_r009_ids(&mut self) {
        let mut first_seen: HashMap<String, usize> = HashMap::new();
        let mut dupes: Vec<(String, usize)> = Vec::new();

        for el in &self.doc.content_elements {
            let tok = &self.doc.tokens[el.token];
            let id = tok.attr("data-odoc");

            if self.doc.block_tag(&el.name) {
                let Some(id) = id else {
                    self.error(
                        "ODOC-R007",
                        el.span.start,
                        format!("block element <{}> is missing its data-odoc id", el.name),
                    );
                    continue;
                };
                if !is_valid_id(&id.value) {
                    let v = id.value.clone();
                    let name = el.name.clone();
                    self.error(
                        "ODOC-R008",
                        el.span.start,
                        format!(
                            "<{name}> data-odoc {v:?} must be exactly 6 characters of [a-z0-9]"
                        ),
                    );
                }
                match first_seen.get(&id.value) {
                    Some(_) => dupes.push((id.value.clone(), el.span.start)),
                    None => {
                        first_seen.insert(id.value.clone(), el.span.start);
                    }
                }
            } else if is_inline_element(&el.name)
                && let Some(id) = id
            {
                let v = id.value.clone();
                let name = el.name.clone();
                self.error(
                    "ODOC-R007",
                    el.span.start,
                    format!("inline element <{name}> must not carry data-odoc (found {v:?})"),
                );
            }
        }

        for (id, at) in dupes {
            self.error(
                "ODOC-R009",
                at,
                format!("data-odoc {id:?} is used more than once; ids must be unique per document"),
            );
        }
    }

    // ---- ODOC-R010 ------------------------------------------------------

    fn r010_explicit_end_tags(&mut self) {
        for issue in &self.doc.nesting {
            let (at, msg) = match issue.kind {
                NestingKind::ImpliedClose => (
                    issue.span.start,
                    format!(
                        "<{}> is closed implicitly; every non-void element needs an explicit end tag",
                        issue.tag
                    ),
                ),
                NestingKind::StrayEnd => (
                    issue.span.start,
                    format!("</{}> has no matching open tag", issue.tag),
                ),
                NestingKind::SelfClosedNonVoid => (
                    issue.span.start,
                    format!(
                        "<{}> is written self-closing; non-void elements need a real end tag",
                        issue.tag
                    ),
                ),
            };
            self.error("ODOC-R010", at, msg);
        }
    }

    // ---- ODOC-R011 ------------------------------------------------------

    fn r011_attribute_form(&mut self) {
        let mut findings = Vec::new();
        for tok in &self.doc.tokens {
            let Token::Start {
                name, attrs, stray, ..
            } = tok
            else {
                continue;
            };
            for a in attrs {
                if a.has_value && a.quote != Quote::Double {
                    let how = match a.quote {
                        Quote::Single => "single-quoted",
                        _ => "unquoted",
                    };
                    findings.push((
                        a.span.start,
                        format!(
                            "attribute `{}` on <{name}> is {how}; all values must be double-quoted",
                            a.name
                        ),
                    ));
                }
            }
            for s in stray {
                findings.push((
                    s.start,
                    format!(
                        "stray junk inside <{name}> tag: {:?}",
                        s.slice(&self.doc.src)
                    ),
                ));
            }
        }
        for (at, msg) in findings {
            self.error("ODOC-R011", at, msg);
        }
    }

    // ---- ODOC-R012 ------------------------------------------------------

    fn r012_content_zone_purity(&mut self) {
        let mut findings = Vec::new();
        for el in &self.doc.content_elements {
            let tok = &self.doc.tokens[el.token];
            if let Some(a) = tok.attr("style") {
                findings.push((
                    a.span.start,
                    format!(
                        "<{}> carries a style attribute; appearance comes from theme tokens only",
                        el.name
                    ),
                ));
            }
            // Owned here rather than by ODOC-R015 so the two rules stay
            // disjoint: these elements are off-whitelist *and* forbidden
            // decoration, and the fixture set demands exactly one report.
            if self.doc.book()
                && el.name == "script"
                && tok
                    .attr("type")
                    .is_some_and(|a| a.value == "application/json")
            {
                continue;
            }
            if matches!(el.name.as_str(), "style" | "script") {
                findings.push((
                    el.span.start,
                    format!("<{}> is not permitted in the content zone", el.name),
                ));
            }
        }
        for (at, msg) in findings {
            self.error("ODOC-R012", at, msg);
        }
    }

    // ---- ODOC-R013 ------------------------------------------------------

    fn r013_island_serialization(&mut self) {
        let Some(zone) = self.doc.zone(ZoneKind::Manifest).cloned() else {
            return;
        };
        let raw = zone.text(self.src());
        let Ok(m) = &self.doc.manifest else {
            return; // invalid JSON is ODOC-R005's finding
        };

        if let Some(off) = raw.find("</") {
            self.error(
                "ODOC-R013",
                zone.inner.start + off,
                "island must not contain the byte sequence `</`; escape `<` as \\u003C",
            );
            return;
        }

        let Some(body) = raw.strip_prefix('\n').and_then(|r| r.strip_suffix('\n')) else {
            self.error(
                "ODOC-R013",
                zone.inner.start,
                "island content must have exactly one LF after the opening tag and before the closing tag",
            );
            return;
        };

        let canonical = manifest::canonical_json(&m.value);
        if body != canonical {
            let at = zone.inner.start
                + 1
                + body
                    .char_indices()
                    .zip(canonical.char_indices())
                    .find(|((_, a), (_, b))| a != b)
                    .map_or(body.len().min(canonical.len()), |((i, _), _)| i);
            let detail = if !manifest::keys_are_sorted(&m.value) {
                "object keys must be sorted by Unicode code point at every level"
            } else if raw.contains('<') {
                "`<` must be escaped as \\u003C"
            } else {
                "content must be the canonical serialization (LF, two-space indent, sorted keys)"
            };
            self.error(
                "ODOC-R013",
                at,
                format!("island is not canonically serialized: {detail}"),
            );
        }
    }

    // ---- ODOC-R014 ------------------------------------------------------

    fn r014_void_form(&mut self) {
        let mut findings = Vec::new();
        for tok in &self.doc.tokens {
            match tok {
                Token::Start {
                    name,
                    self_closing,
                    span,
                    ..
                } if *self_closing && is_void(name) => {
                    findings.push((
                        span.start,
                        format!("<{name}> must be written without a trailing `/`"),
                    ));
                }
                Token::End { name, span } if is_void(name) => {
                    findings.push((
                        span.start,
                        format!("void element <{name}> must not have an end tag"),
                    ));
                }
                _ => {}
            }
        }
        for (at, msg) in findings {
            self.error("ODOC-R014", at, msg);
        }
    }

    // ---- ODOC-R015 ------------------------------------------------------

    fn r015_content_whitelist(&mut self) {
        if self.doc.book() {
            if let Err(err) = crate::sheet::parse(self.doc) {
                self.error(
                    "ODOC-R015",
                    self.doc
                        .zone(ZoneKind::Content)
                        .map_or(0, |z| z.inner.start),
                    err.payload.message,
                );
            }
            return;
        }
        if self.doc.deck() {
            let bad = self.doc.blocks.iter().find(|b| {
                let parent = b.parent.map(|p| self.doc.blocks[p].tag.as_str());
                match b.tag.as_str() {
                    "section" => {
                        parent.is_some()
                            || b.children
                                .first()
                                .is_none_or(|i| self.doc.blocks[*i].tag != "h1")
                            || b.children
                                .iter()
                                .filter(|i| self.doc.blocks[**i].tag == "aside")
                                .count()
                                > 1
                    }
                    "aside" => parent != Some("section") || !b.children.is_empty(),
                    _ => parent.is_none(),
                }
            });
            // Only comments and whitespace are allowed outside section spans.
            let mut end = 0;
            let stray = self.doc.zone(ZoneKind::Content).and_then(|z| {
                let mut roots = self.doc.roots.iter().peekable();
                self.doc.tokens.iter().find(|tok| {
                    let at = tok.span().start;
                    if at < z.inner.start || at >= z.inner.end || at < end {
                        return false;
                    }
                    if let Some(&&i) = roots.peek()
                        && self.doc.blocks[i].span.start == at
                    {
                        end = self.doc.blocks[i].span.end;
                        roots.next();
                        return false;
                    }
                    match tok {
                        Token::Comment { .. } => false,
                        Token::Text { span } => !span.slice(&self.doc.src).trim().is_empty(),
                        _ => true,
                    }
                })
            });
            if let Some(tok) = stray {
                self.error(
                    "ODOC-R015",
                    tok.span().start,
                    "only slide sections may appear at the root of a deck",
                );
            } else if self.doc.roots.is_empty() || bad.is_some() {
                self.error("ODOC-R015",bad.map_or(0,|b|b.span.start),"a deck needs top-level sections, each led by an h1 with at most one notes aside");
            }
        }
        let mut findings = Vec::new();
        for el in &self.doc.content_elements {
            // `style`/`script` belong to ODOC-R012 (see there).
            if matches!(el.name.as_str(), "style" | "script") {
                continue;
            }
            if !self.doc.block_tag(&el.name) && !is_inline_element(&el.name) {
                findings.push((
                    el.span.start,
                    format!("<{}> is not in the v0.1 content model", el.name),
                ));
            }
        }
        for (at, msg) in findings {
            self.error("ODOC-R015", at, msg);
        }
    }

    /// §4: `slide` and `sheet` are valid v0.1 values so future files are not
    /// rejected, but v0.1 tools "SHOULD report them as valid-but-unsupported".
    /// Silence here would let an agent believe a slide deck is fully handled.
    fn unsupported_type_warning(&mut self) {
        let Some(doc_type) = self.doc.doc_type() else {
            return;
        };
        if !doc_type.is_supported_v01() && !self.doc.deck() && !self.doc.book() {
            self.warn(
                "UNSUPPORTED_TYPE",
                0,
                format!(
                    "type \"{}\" is valid but unsupported in v0.1: its content model and runtime are unspecified, and mutation is refused",
                    doc_type.as_str()
                ),
            );
        }
    }

    // ---- §11 budgets (warnings, not errors) ---------------------------

    fn budget_warnings(&mut self) {
        let b = budget::measure(self.doc);
        if !b.overhead_ok() {
            self.warn(
                "BUDGET",
                0,
                format!(
                    "fixed overhead {} B exceeds the {} B ceiling (§11 tripwire — reopens D-0004/D-0002)",
                    b.fixed_overhead, b.overhead_ceiling
                ),
            );
        }
        if let Some(ratio) = b.markup_ratio
            && ratio > budget::MARKUP_RATIO_CEILING
        {
            self.warn(
                "BUDGET",
                0,
                format!(
                    "markup ratio {ratio:.2} exceeds the {:.1} ceiling (§11 tripwire — reopens D-0004)",
                    budget::MARKUP_RATIO_CEILING
                ),
            );
        }
    }
}

/// `sha256-` + standard-base64 SHA-256 of the runtime's stored bytes.
pub fn runtime_hash(body: &str) -> String {
    let digest = Sha256::digest(body.as_bytes());
    format!(
        "sha256-{}",
        base64::engine::general_purpose::STANDARD.encode(digest)
    )
}

pub fn is_valid_id(s: &str) -> bool {
    s.len() == 6
        && s.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
}

fn is_semver(s: &str) -> bool {
    let core = s.split(['-', '+']).next().unwrap_or("");
    let parts: Vec<&str> = core.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|c| c.is_ascii_digit()))
}

/// §3.2 permits exactly three selector shapes. A prefix test is not enough
/// for any of them: `#odoc-contentious` merely *starts with* `#odoc-content`,
/// and `:root p` / `.odoc-lead p` bury an element selector — the very thing
/// ODOC-R006 exists to keep out of the theme zone — behind a permitted head.
fn is_permitted_selector(sel: &str) -> bool {
    let sel = sel.trim();
    if sel.is_empty() {
        return false;
    }

    // 1. `:root` — custom-property tokens and page-level defaults. Alone:
    //    anything descending from it is an unscoped element selector.
    if sel == ":root" {
        return true;
    }

    let head = first_compound(sel);

    // 2. Selectors beginning with `#odoc-content`. Descendants are explicitly
    //    allowed here (`#odoc-content h1`) because they are content-scoped.
    if let Some(rest) = head.strip_prefix("#odoc-content")
        && !rest.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return true;
    }

    // 3. A single compound of `odoc-` classes, unscoped (`.odoc-lead`,
    //    `.odoc-note.odoc-lead`). Scoped forms are covered by case 2.
    head == sel && is_odoc_class_compound(sel)
}

/// The selector text up to the first combinator or descendant space.
fn first_compound(sel: &str) -> &str {
    let end = sel
        .find(|c: char| c.is_whitespace() || matches!(c, '>' | '+' | '~'))
        .unwrap_or(sel.len());
    &sel[..end]
}

fn is_odoc_class_compound(compound: &str) -> bool {
    // Allow a trailing pseudo-class/element (`.odoc-note::before`).
    let base = match compound.find(':') {
        Some(i) => &compound[..i],
        None => compound,
    };
    let Some(classes) = base.strip_prefix('.') else {
        return false;
    };
    !classes.is_empty()
        && classes.split('.').all(|c| {
            c.strip_prefix("odoc-").is_some_and(|name| {
                !name.is_empty()
                    && name
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            })
        })
}

enum CssItem {
    Selector(String),
    AtRule(String),
}

struct CssFound {
    kind: CssItem,
    offset: usize,
}

/// Extract top-level selectors and at-rule names from theme CSS, descending
/// into `@media` blocks (whose contents face the same selector rules) but
/// never into declaration blocks.
fn scan_css(css: &str) -> Vec<CssFound> {
    let mut out = Vec::new();
    scan_css_into(css, 0, &mut out);
    out
}

/// Iterative on purpose. Recursing per `@media` let a theme of deeply
/// nested at-rules overflow the stack and abort `validate` — the same
/// crash class `MAX_NESTING_DEPTH` guards for the block tree, and no more
/// acceptable here.
fn scan_css_into(css: &str, base: usize, out: &mut Vec<CssFound>) {
    let b = css.as_bytes();
    let mut i = 0usize;
    let mut prelude_start = 0usize;
    // Nesting depth, and the depth at which a declaration block began.
    // Inside a declaration block there are no selectors, only properties.
    let mut depth = 0usize;
    let mut skip_from: Option<usize> = None;

    while i < b.len() {
        // Comments never carry selectors.
        if b[i] == b'/' && b.get(i + 1) == Some(&b'*') {
            let end = css[i..].find("*/").map_or(css.len(), |o| i + o + 2);
            if prelude_start == i {
                prelude_start = end;
            }
            i = end;
            continue;
        }
        // A brace inside a string is not a block delimiter. Without this,
        // a legitimate `content: "}"` desynchronizes the scanner and
        // ODOC-R006 fires on valid theme CSS.
        if b[i] == b'"' || b[i] == b'\'' {
            i = skip_css_string(css, i);
            continue;
        }

        match b[i] {
            b'{' => {
                depth += 1;
                if skip_from.is_none() {
                    let prelude = &css[prelude_start..i];
                    let at = base + prelude_start + prelude.len() - prelude.trim_start().len();
                    let prelude = prelude.trim();

                    match at_rule_name(prelude) {
                        Some(name) => {
                            out.push(CssFound {
                                kind: CssItem::AtRule(name.clone()),
                                offset: at - base,
                            });
                            // `@media` wraps ordinary rules, so its body is
                            // scanned; every other at-rule body is
                            // declarations.
                            if name != "media" {
                                skip_from = Some(depth);
                            }
                        }
                        None => {
                            for part in prelude.split(',') {
                                out.push(CssFound {
                                    kind: CssItem::Selector(part.trim().to_string()),
                                    offset: at - base,
                                });
                            }
                            skip_from = Some(depth);
                        }
                    }
                }
                i += 1;
                prelude_start = i;
            }
            b'}' => {
                if skip_from == Some(depth) {
                    skip_from = None;
                }
                depth = depth.saturating_sub(1);
                i += 1;
                prelude_start = i;
            }
            // A statement at-rule ends at `;` with no block: `@import url(…);`.
            // Without this branch it merges into the *next* prelude, which
            // both hides the at-rule and masks whatever selector follows —
            // `@charset "utf-8"; p { }` reported neither.
            b';' if skip_from.is_none() => {
                let stmt = &css[prelude_start..i];
                let at = base + prelude_start + stmt.len() - stmt.trim_start().len();
                if let Some(name) = at_rule_name(stmt.trim()) {
                    out.push(CssFound {
                        kind: CssItem::AtRule(name),
                        offset: at - base,
                    });
                }
                i += 1;
                prelude_start = i;
            }
            _ => i += 1,
        }
    }
}

/// The lowercased at-rule name of a prelude, or `None` if it is a selector.
fn at_rule_name(prelude: &str) -> Option<String> {
    let rest = prelude.strip_prefix('@')?;
    let name = rest
        .split(|c: char| c.is_whitespace() || c == '(' || c == '"' || c == '\'')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    (!name.is_empty()).then_some(name)
}

/// Index just past a CSS string literal starting at `open`.
fn skip_css_string(css: &str, open: usize) -> usize {
    let b = css.as_bytes();
    let quote = b[open];
    let mut i = open + 1;
    while i < b.len() {
        match b[i] {
            b'\\' => i += 2, // escaped character, including an escaped quote
            c if c == quote => return i + 1,
            _ => i += 1,
        }
    }
    b.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_must_be_six_base36_chars() {
        assert!(is_valid_id("a7k2mq"));
        assert!(!is_valid_id("k7f2"));
        assert!(!is_valid_id("A7K2MQ"));
        assert!(!is_valid_id("a7k2mq7"));
    }

    #[test]
    fn semver_accepts_prerelease() {
        assert!(is_semver("0.1.0-stub"));
        assert!(is_semver("1.2.3"));
        assert!(!is_semver("0.1"));
        assert!(!is_semver("v1.2.3"));
    }

    #[test]
    fn permitted_selectors() {
        for ok in [
            ":root",
            "#odoc-content",
            "#odoc-content h1",
            "#odoc-content>h1",
            "#odoc-content:hover",
            "#odoc-content .odoc-lead",
            ".odoc-lead",
            ".odoc-note.odoc-lead",
            ".odoc-note::before",
        ] {
            assert!(is_permitted_selector(ok), "{ok:?} should be permitted");
        }
    }

    #[test]
    fn rejected_selectors_that_a_prefix_test_would_wave_through() {
        for bad in [
            "p",
            "body > main",
            // Extends the id rather than matching it.
            "#odoc-contentious",
            "#odoc-content-wrapper",
            // An element selector hiding behind a permitted head — exactly
            // what ODOC-R006 exists to forbid.
            ":root p",
            ".odoc-lead p",
            ".odoc-lead p em",
            ".odoc-lead > span",
            // Not an odoc- token.
            ".lead",
            ".odoc-",
            ".odoc-lead.other",
        ] {
            assert!(!is_permitted_selector(bad), "{bad:?} should be rejected");
        }
    }

    #[test]
    fn css_strings_do_not_desynchronize_brace_matching() {
        // `content: "}"` is legitimate CSS; treating that brace as a block
        // delimiter made ODOC-R006 fire on a valid theme.
        let css = r#"#odoc-content h1::before { content: "}" } :root { --x: 1 }"#;
        let found = scan_css(css);
        let sels: Vec<&str> = found
            .iter()
            .filter_map(|i| match &i.kind {
                CssItem::Selector(s) => Some(s.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(sels, vec!["#odoc-content h1::before", ":root"]);
        assert!(sels.iter().all(|s| is_permitted_selector(s)));
    }

    #[test]
    fn css_scanner_skips_declarations_and_descends_into_media() {
        let css = ":root { --x: 1; } @media print { p { color: red } }";
        let items = scan_css(css);
        let sels: Vec<&str> = items
            .iter()
            .filter_map(|i| match &i.kind {
                CssItem::Selector(s) => Some(s.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(sels, vec![":root", "p"]);
    }

    #[test]
    fn runtime_hash_matches_the_pinned_paginator() {
        let doc = Document::parse(include_str!("../../../spec/fixtures/doc-minimal.html"));
        let zone = doc.zone(ZoneKind::Runtime).expect("runtime zone");
        let stored = doc.tokens[zone.token]
            .attr("data-odoc-hash")
            .expect("hash attr")
            .value
            .clone();
        assert_eq!(
            zone.text(&doc.src),
            include_str!("../../../runtime/pinned.js")
        );
        assert!(zone.text(&doc.src).len() <= 80000);
        assert_eq!(runtime_hash(zone.text(&doc.src)), stored);
    }
}
