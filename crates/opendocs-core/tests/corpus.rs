//! The executable conformance corpus (D-0009, S-0004).
//!
//! Cases live in `spec/corpus/*.json` (the dense sidecar) and embedded in
//! `spec/format-v0.1.md` as ` ```odoc-case ` fenced blocks (the teaching
//! examples); one runner covers both. Expected findings are **exhaustive**:
//! set equality on `{rule, line, col}` including warnings and advisories,
//! so "nothing else fires" and "nothing fires" need no extra machinery
//! (html5lib's mechanism — see the 2026-07-24 correctness-engineering
//! memo). `spec/corpus/README.md` documents the case format.

use base64::Engine as _;
use opendocs_core::doc::ZoneKind;
use opendocs_core::{Document, validate};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fmt;
use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn corpus_dir() -> PathBuf {
    repo_root().join("spec/corpus")
}

fn fixtures_dir() -> PathBuf {
    repo_root().join("spec/fixtures")
}

fn spec_source() -> String {
    std::fs::read_to_string(repo_root().join("spec/format-v0.1.md")).expect("spec reads")
}

// ---- case model ---------------------------------------------------------

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    id: String,
    desc: String,
    #[serde(default)]
    skeleton: Option<String>,
    #[serde(default)]
    splice: Option<Splice>,
    #[serde(default)]
    document: Option<String>,
    #[serde(default)]
    document_base64: Option<String>,
    findings: Vec<Expected>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Splice {
    zone: String,
    content: String,
}

#[derive(Debug, Deserialize, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
struct Expected {
    rule: String,
    line: usize,
    col: usize,
}

impl fmt::Display for Expected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}:{}", self.rule, self.line, self.col)
    }
}

/// Where a case came from, for failure messages.
#[derive(Debug, Clone)]
enum Source {
    Sidecar(String),
    /// 1-based line of the opening fence in the spec.
    Spec(usize),
}

impl fmt::Display for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sidecar(file) => write!(f, "spec/corpus/{file}"),
            Self::Spec(line) => write!(f, "spec/format-v0.1.md:{line}"),
        }
    }
}

fn zone_kind(name: &str) -> Option<ZoneKind> {
    ZoneKind::ORDER.into_iter().find(|k| k.label() == name)
}

// ---- loading ------------------------------------------------------------

fn sidecar_cases() -> Vec<(Source, Case)> {
    // Top-level case files plus `generated/` (D-0009 §4: the linter treats
    // generated files identically — so the loader must actually see them;
    // a sweep that lands unexecuted is the silent-rot class this corpus
    // exists to prevent).
    let mut files: Vec<PathBuf> = std::fs::read_dir(corpus_dir())
        .expect("spec/corpus exists")
        .map(|e| e.expect("entry").path())
        .filter(|p| {
            p.extension().is_some_and(|e| e == "json")
                && p.file_name().is_some_and(|n| n != "skeletons.json")
        })
        .collect();
    let generated = corpus_dir().join("generated");
    if generated.is_dir() {
        files.extend(
            std::fs::read_dir(&generated)
                .expect("generated dir reads")
                .map(|e| e.expect("entry").path())
                .filter(|p| p.extension().is_some_and(|e| e == "json")),
        );
    }
    files.sort();

    let mut out = Vec::new();
    for path in files {
        let name = path
            .file_name()
            .expect("name")
            .to_string_lossy()
            .into_owned();
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("reading {}: {e}", path.display()));
        let cases: Vec<Case> = serde_json::from_str(&text)
            .unwrap_or_else(|e| panic!("{name} is not a valid corpus file: {e}"));
        out.extend(
            cases
                .into_iter()
                .map(|c| (Source::Sidecar(name.clone()), c)),
        );
    }
    out
}

/// Extract ` ```odoc-case ` fences from the spec. Header forms:
/// `odoc-case <id> splice <skeleton> <zone>` and `odoc-case <id> document`.
/// A line holding only `.` separates input from findings (`RULE line:col`,
/// one per line). A fence body is newline-bounded, so a splice body
/// composes as `"\n" + body + "\n"` — the same bytes a sidecar case writes
/// explicitly.
fn embedded_cases(spec: &str) -> Vec<(Source, Case)> {
    let mut out = Vec::new();
    let mut lines = spec.lines().enumerate();
    while let Some((i, line)) = lines.next() {
        let Some(info) = line.trim().strip_prefix("```odoc-case ") else {
            continue;
        };
        let fence_line = i + 1;
        let header: Vec<&str> = info.split_whitespace().collect();

        let mut body: Vec<&str> = Vec::new();
        let mut findings_lines: Vec<&str> = Vec::new();
        let mut in_findings = false;
        let mut closed = false;
        for (_, l) in lines.by_ref() {
            if l.trim() == "```" {
                closed = true;
                break;
            }
            if l == "." {
                assert!(
                    !in_findings,
                    "two `.` separators in the odoc-case at spec line {fence_line}"
                );
                in_findings = true;
            } else if in_findings {
                findings_lines.push(l);
            } else {
                body.push(l);
            }
        }
        assert!(closed, "unclosed odoc-case fence at spec line {fence_line}");
        assert!(
            in_findings,
            "odoc-case at spec line {fence_line} has no `.` separator"
        );

        let findings = findings_lines
            .iter()
            .filter(|l| !l.trim().is_empty())
            .map(|l| {
                let (rule, pos) = l
                    .trim()
                    .split_once(' ')
                    .unwrap_or_else(|| panic!("bad finding line {l:?} at spec line {fence_line}"));
                let (line, col) = pos.split_once(':').unwrap_or_else(|| {
                    panic!("bad finding position {pos:?} at spec line {fence_line}")
                });
                Expected {
                    rule: rule.to_string(),
                    line: line.parse().expect("finding line number"),
                    col: col.parse().expect("finding column number"),
                }
            })
            .collect();

        let case = match header.as_slice() {
            [id, "splice", skeleton, zone] => Case {
                id: (*id).to_string(),
                desc: format!("embedded example at spec line {fence_line}"),
                skeleton: Some((*skeleton).to_string()),
                splice: Some(Splice {
                    zone: (*zone).to_string(),
                    content: format!("\n{}\n", body.join("\n")),
                }),
                document: None,
                document_base64: None,
                findings,
            },
            [id, "document"] => Case {
                id: (*id).to_string(),
                desc: format!("embedded example at spec line {fence_line}"),
                skeleton: None,
                splice: None,
                document: Some(format!("{}\n", body.join("\n"))),
                document_base64: None,
                findings,
            },
            other => panic!("bad odoc-case header {other:?} at spec line {fence_line}"),
        };
        out.push((Source::Spec(fence_line), case));
    }
    out
}

fn all_cases() -> Vec<(Source, Case)> {
    let mut cases = sidecar_cases();
    cases.extend(embedded_cases(&spec_source()));
    cases
}

// ---- skeletons ----------------------------------------------------------

fn skeleton_pins() -> Vec<(String, String)> {
    let text =
        std::fs::read_to_string(corpus_dir().join("skeletons.json")).expect("skeletons.json reads");
    let map: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(&text).expect("skeletons.json is an object");
    map.into_iter()
        .map(|(k, v)| (k, v.as_str().expect("pin is a string").to_string()))
        .collect()
}

fn skeleton_source(name: &str) -> String {
    std::fs::read_to_string(fixtures_dir().join(format!("{name}.html")))
        .unwrap_or_else(|e| panic!("skeleton {name} reads: {e}"))
}

fn sha256_pin(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    format!(
        "sha256-{}",
        base64::engine::general_purpose::STANDARD.encode(digest)
    )
}

// ---- composition --------------------------------------------------------

/// The composed document, or `Err(())` when `document_base64` decodes to
/// bytes that are not UTF-8 — which the runner treats as one synthesized
/// ODOC-R001 error at 1:1 (files are UTF-8 end to end; tools refuse such
/// input before parsing).
fn compose(case: &Case) -> Result<String, ()> {
    if let Some(b64) = &case.document_base64 {
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(b64)
            .unwrap_or_else(|e| panic!("case {}: document_base64 does not decode: {e}", case.id));
        return String::from_utf8(bytes).map_err(|_| ());
    }
    if let Some(doc) = &case.document {
        return Ok(doc.clone());
    }

    let skeleton = case.skeleton.as_ref().expect("linted: splice has skeleton");
    let splice = case.splice.as_ref().expect("linted: splice case");
    let src = skeleton_source(skeleton);
    let kind = zone_kind(&splice.zone)
        .unwrap_or_else(|| panic!("case {}: unknown zone {:?}", case.id, splice.zone));
    let doc = Document::parse(src.clone());
    let zone = doc
        .zone(kind)
        .unwrap_or_else(|| panic!("skeleton {skeleton} has no {} zone", splice.zone));
    let mut out = String::with_capacity(src.len() + splice.content.len());
    out.push_str(&src[..zone.inner.start]);
    out.push_str(&splice.content);
    out.push_str(&src[zone.inner.end..]);
    Ok(out)
}

fn findings_of(composed: &Result<String, ()>) -> BTreeSet<Expected> {
    match composed {
        Err(()) => [Expected {
            rule: "ODOC-R001".to_string(),
            line: 1,
            col: 1,
        }]
        .into_iter()
        .collect(),
        Ok(src) => {
            let doc = Document::parse(src.clone());
            validate::validate(&doc)
                .iter()
                .map(|f| Expected {
                    rule: f.code.to_string(),
                    line: f.line,
                    col: f.col,
                })
                .collect()
        }
    }
}

// ---- the runner ---------------------------------------------------------

#[test]
fn every_case_yields_exactly_its_expected_findings() {
    let cases = all_cases();
    assert!(!cases.is_empty(), "the corpus must not be empty");

    let mut failures = Vec::new();
    for (source, case) in &cases {
        let composed = compose(case);
        let actual = findings_of(&composed);
        let expected: BTreeSet<Expected> = case.findings.iter().cloned().collect();
        if actual != expected {
            let fmt_set = |s: &BTreeSet<Expected>| {
                if s.is_empty() {
                    "(none)".to_string()
                } else {
                    s.iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(", ")
                }
            };
            // The drop-guard idea from lol-html: a failure dumps the
            // composed document, so splice indirection costs nothing when
            // debugging.
            failures.push(format!(
                "case {} ({}) from {source}\n  expected: {}\n  actual:   {}\n  composed document:\n----\n{}\n----",
                case.id,
                case.desc,
                fmt_set(&expected),
                fmt_set(&actual),
                match &composed {
                    Ok(s) => s.as_str(),
                    Err(()) => "(not UTF-8)",
                }
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} corpus cases failed:\n\n{}",
        failures.len(),
        cases.len(),
        failures.join("\n\n")
    );
}

// ---- the linter ---------------------------------------------------------

#[test]
fn corpus_lint() {
    let cases = all_cases();
    let pins = skeleton_pins();
    let advisories = validate::ADVISORIES;
    let rule_ids: BTreeSet<&str> = validate::RULES.iter().map(|r| r.id).collect();

    // The extraction path must never silently rot to zero — the spec is
    // supposed to carry executable examples (D-0009's CommonMark half).
    assert!(
        cases.iter().any(|(s, _)| matches!(s, Source::Spec(_))),
        "spec/format-v0.1.md contains no odoc-case examples"
    );

    let mut ids = BTreeSet::new();
    for (source, case) in &cases {
        let ctx = format!("case {} from {source}", case.id);

        assert!(
            case.id.len() == 6
                && case
                    .id
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()),
            "{ctx}: id must be 6 chars of [a-z0-9]"
        );
        assert!(ids.insert(case.id.clone()), "{ctx}: duplicate case id");
        assert!(!case.desc.is_empty(), "{ctx}: desc is required");

        let variants = [
            case.splice.is_some(),
            case.document.is_some(),
            case.document_base64.is_some(),
        ];
        assert_eq!(
            variants.iter().filter(|v| **v).count(),
            1,
            "{ctx}: exactly one of splice/document/document_base64"
        );
        assert_eq!(
            case.skeleton.is_some(),
            case.splice.is_some(),
            "{ctx}: skeleton if and only if splice"
        );

        if let Some(splice) = &case.splice {
            assert!(
                zone_kind(&splice.zone).is_some(),
                "{ctx}: unknown zone {:?}",
                splice.zone
            );
            let skeleton = case.skeleton.as_ref().expect("checked above");
            assert!(
                pins.iter().any(|(name, _)| name == skeleton),
                "{ctx}: skeleton {skeleton:?} is not pinned in skeletons.json"
            );
        }

        for f in &case.findings {
            assert!(
                rule_ids.contains(f.rule.as_str()) || advisories.contains(&f.rule.as_str()),
                "{ctx}: {:?} is neither a spec rule nor a known advisory",
                f.rule
            );
        }
    }
}

/// The anti-rot guard for the splice mechanism (D-0009): skeletons are
/// hash-pinned, and every unspliced skeleton validates to zero findings.
/// Editing a skeleton is deliberate — update the pin, re-run the corpus,
/// fix the churn knowingly.
#[test]
fn skeletons_match_their_pins_and_validate_clean() {
    let pins = skeleton_pins();
    assert!(
        !pins.is_empty(),
        "skeletons.json must pin at least one skeleton"
    );
    for (name, pin) in pins {
        let src = skeleton_source(&name);
        let actual = sha256_pin(src.as_bytes());
        assert_eq!(
            actual, pin,
            "skeleton {name} does not match its pin — if the edit was deliberate, \
             update skeletons.json and re-run the corpus"
        );
        let doc = Document::parse(src);
        let findings = validate::validate(&doc);
        assert!(
            findings.is_empty(),
            "unspliced skeleton {name} must validate to zero findings: {findings:#?}"
        );
    }
}

/// The spec's §8 rule table and the code's RULES table must agree exactly
/// (S-0004 review: before this test, deleting a row from §8 — or adding a
/// phantom one — failed nothing; the coverage meta-test anchored on the
/// code alone, so spec-vs-code drift in the rule namespace was invisible).
#[test]
fn spec_rule_table_and_code_rules_agree() {
    let spec = spec_source();
    let spec_ids: BTreeSet<String> = spec
        .lines()
        .filter_map(|l| {
            let rest = l.strip_prefix("| ODOC-R")?;
            let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
            (digits.len() == 3).then(|| format!("ODOC-R{digits}"))
        })
        .collect();
    let code_ids: BTreeSet<String> = validate::RULES.iter().map(|r| r.id.to_string()).collect();
    assert!(!spec_ids.is_empty(), "no §8 rule rows found in the spec");
    assert_eq!(
        spec_ids, code_ids,
        "spec §8 rule table and validate::RULES have drifted"
    );
}

/// Every document-state rule the spec declares is cited by at least one
/// case; op rules (ODOC-R016) constrain editing tools, not files at rest,
/// and are exempt.
#[test]
fn every_document_state_rule_is_cited_by_at_least_one_case() {
    let cited: BTreeSet<String> = all_cases()
        .iter()
        .flat_map(|(_, c)| c.findings.iter().map(|f| f.rule.clone()))
        .collect();
    let missing: Vec<&str> = validate::RULES
        .iter()
        .filter(|r| !r.op_rule && !cited.contains(r.id))
        .map(|r| r.id)
        .collect();
    assert!(
        missing.is_empty(),
        "rules with no corpus case citing them: {missing:?}"
    );
}

#[test]
fn writes_refuse_invalid_or_unsupported_corpus_inputs() {
    use opendocs_core::mutation::{Change, Op, transform};
    let mut covered = BTreeSet::new();
    for (_, case) in all_cases() {
        if let Ok(source) = compose(&case)
            && case.findings.iter().any(|f| f.rule != "BUDGET")
        {
            let op = Op::Remove {
                id: "a7k2mq".into(),
            };
            let err = transform(source, Change::Batch(vec![op]))
                .err()
                .expect("write must fail before rewriting");
            assert!(
                case.findings.iter().any(|f| f.rule == err.payload.code),
                "{}: {err}",
                case.id
            );
            covered.insert(err.payload.code);
        }
    }
    for code in [
        "ODOC-R009",
        "ODOC-R017",
        "UNSUPPORTED_VERSION",
        "UNSUPPORTED_TYPE",
    ] {
        assert!(covered.contains(code), "{code}")
    }
}

#[test]
fn r016_checks_targets_and_anchors_in_both_orders() {
    use opendocs_core::mutation::{Change, Op, transform};
    let source = std::fs::read_to_string(fixtures_dir().join("web-article.html")).unwrap();
    let parent = Op::Remove {
        id: "q9zf3b".into(),
    };
    let nested = Op::Move {
        id: "m3q7ka".into(),
        after: Some("u2kr8d".into()),
        before: None,
    };
    for ops in [vec![parent.clone(), nested.clone()], vec![nested, parent]] {
        assert_eq!(
            transform(source.clone(), Change::Batch(ops))
                .err()
                .unwrap()
                .payload
                .code,
            "ODOC-R016"
        );
    }
}
