//! Conformance against the S-0001 fixture set.
//!
//! `spec/fixtures/invalid/README.md` states the contract this enforces:
//! each invalid fixture violates **exactly one** rule, and a conforming
//! validator must report that rule and no other. That "no other" half is
//! the load-bearing part — it is what keeps rules from quietly overlapping.

use opendocs_core::{Document, validate};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec/fixtures")
}

fn read(path: &Path) -> Document {
    let src =
        std::fs::read_to_string(path).unwrap_or_else(|e| panic!("reading {}: {e}", path.display()));
    Document::parse(src)
}

fn rules_reported(findings: &[validate::Finding]) -> BTreeSet<&'static str> {
    findings
        .iter()
        .filter(|f| f.severity == validate::Severity::Error)
        .map(|f| f.code)
        .collect()
}

#[test]
fn valid_fixtures_report_nothing() {
    for name in ["web-minimal.html", "web-article.html", "doc-minimal.html"] {
        let doc = read(&fixtures_dir().join(name));
        let findings = validate::validate(&doc);
        assert!(
            findings.is_empty(),
            "{name} should be clean, got: {:#?}",
            findings
        );
    }
}

#[test]
fn each_invalid_fixture_reports_exactly_its_own_rule() {
    let dir = fixtures_dir().join("invalid");
    let mut checked = 0;

    let mut entries: Vec<PathBuf> = std::fs::read_dir(&dir)
        .expect("invalid fixtures dir")
        .map(|e| e.expect("dir entry").path())
        .filter(|p| p.extension().is_some_and(|e| e == "html"))
        .collect();
    entries.sort();

    for path in entries {
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .expect("fixture stem");
        // `odoc-r007-missing-id` → `ODOC-R007`
        let expected = stem
            .split('-')
            .nth(1)
            .map(|r| r.to_uppercase())
            .map(|r| format!("ODOC-{r}"))
            .expect("rule id in fixture name");

        let doc = read(&path);
        let findings = validate::validate(&doc);
        let reported = rules_reported(&findings);

        assert_eq!(
            reported.iter().copied().collect::<Vec<_>>(),
            vec![expected.as_str()],
            "{stem} must report exactly {expected}; findings: {findings:#?}"
        );
        checked += 1;
    }

    // Every document-state rule has a fixture; only the op rule does not.
    let state_rules = validate::RULES.iter().filter(|r| !r.op_rule).count();
    assert_eq!(
        checked, state_rules,
        "fixture count should match the number of document-state rules"
    );
}

#[test]
fn valid_fixtures_are_within_their_budgets() {
    for name in ["web-minimal.html", "web-article.html", "doc-minimal.html"] {
        let doc = read(&fixtures_dir().join(name));
        let b = opendocs_core::budget::measure(&doc);
        assert!(b.overhead_ok(), "{name} overhead: {b:?}");
        assert!(b.ratio_ok(), "{name} ratio: {b:?}");
    }
}

// ---- regressions -------------------------------------------------------
//
// Each of these was a false negative or a crash found in review. The
// fixture set is necessarily one-file-per-rule; these cover the cases a
// minimal single-rule corruption cannot express.

fn web_minimal() -> String {
    std::fs::read_to_string(fixtures_dir().join("web-minimal.html")).expect("fixture reads")
}

fn codes(src: &str) -> Vec<&'static str> {
    let doc = Document::parse(src.to_string());
    validate::validate(&doc)
        .iter()
        .filter(|f| f.severity == validate::Severity::Error)
        .map(|f| f.code)
        .collect()
}

#[test]
fn zones_moved_into_the_body_are_caught() {
    // Order alone stays canonical when every zone moves to <body>, and the
    // file still renders — so this passed clean until zone containment was
    // checked. §2's skeleton puts zones 1-3 in <head>.
    let src = web_minimal();
    let zones_start = src.find("<style id=\"odoc-theme\">").expect("theme zone");
    let head_end = src.find("</head>").expect("head end");
    let zones = &src[zones_start..head_end];
    let moved = format!("{}{}", &src[..zones_start], &src[head_end..])
        .replace("<body>\n", &format!("<body>\n{zones}"));

    // One finding per misplaced zone (theme, manifest, agent-prompt), and
    // nothing but ODOC-R002 — the relocation breaks no other rule.
    let reported = codes(&moved);
    assert_eq!(reported.len(), 3, "got {reported:?}");
    assert!(
        reported.iter().all(|c| *c == "ODOC-R002"),
        "got {reported:?}"
    );
}

#[test]
fn content_zone_moved_into_the_head_is_caught() {
    let src = web_minimal();
    let main_start = src
        .find("<main id=\"odoc-content\">")
        .expect("content zone");
    let main_end = src.find("</main>").expect("content end") + "</main>\n".len();
    let content = &src[main_start..main_end];
    let moved = format!("{}{}", &src[..main_start], &src[main_end..])
        .replace("</head>", &format!("{content}</head>"));

    assert!(
        codes(&moved).contains(&"ODOC-R002"),
        "got {:?}",
        codes(&moved)
    );
}

#[test]
fn selectors_that_only_look_content_scoped_are_caught() {
    // A prefix test waved all three of these through.
    for bad in [
        "#odoc-contentious { color: red }\n",
        ":root p { color: red }\n",
        ".odoc-lead p { color: red }\n",
    ] {
        let src = web_minimal().replace("#odoc-content {", &format!("{bad}#odoc-content {{"));
        assert_eq!(codes(&src), vec!["ODOC-R006"], "should reject {bad:?}");
    }
}

#[test]
fn malformed_input_reports_rules_instead_of_panicking() {
    // A validator that crashes on a broken file is useless precisely when
    // it is needed. None of these may panic.
    for src in [
        "",
        "<",
        "<é",
        "<!doctype html><html lang=\"en\"><head>",
        "&",
        "<p data-odoc=\"aaaaaa\">Hello &0123456789é x.</p>",
        "<script id=\"odoc-runtime\">unterminated",
    ] {
        let doc = Document::parse(src.to_string());
        let _ = validate::validate(&doc);
        let _ = opendocs_core::markdown::to_markdown(&doc);
        let _ = opendocs_core::budget::measure(&doc);
    }
}

#[test]
fn valid_documents_with_a_bare_ampersand_stay_valid() {
    let src = web_minimal().replace(
        "Hello, opendocs.",
        "Strunk &amp; White, and a bare &0123456789é too.",
    );
    assert_eq!(codes(&src), Vec::<&str>::new());
}

#[test]
fn slide_and_sheet_types_warn_as_valid_but_unsupported() {
    // §4: valid values so v0.1 readers don't reject future files, but tools
    // "SHOULD report them as valid-but-unsupported".
    let src =
        std::fs::read_to_string(fixtures_dir().join("doc-minimal.html")).expect("fixture reads");
    for kind in ["slide", "sheet"] {
        let swapped = src.replace("\"type\": \"doc\"", &format!("\"type\": \"{kind}\""));
        let doc = Document::parse(swapped);
        let findings = validate::validate(&doc);
        assert!(
            !findings
                .iter()
                .any(|f| f.severity == validate::Severity::Error),
            "{kind} should be valid: {findings:#?}"
        );
        assert!(
            findings
                .iter()
                .any(|f| f.code == "UNSUPPORTED_TYPE" && f.severity == validate::Severity::Warning),
            "{kind} should warn as unsupported: {findings:#?}"
        );
    }
}

#[test]
fn advisory_codes_never_squat_on_the_rule_namespace() {
    // §1: a rule id "never changes meaning once published". Advisories are
    // not rules, so they must not look like one.
    let published: Vec<&str> = validate::RULES.iter().map(|r| r.id).collect();
    for code in ["BUDGET", "UNSUPPORTED_TYPE"] {
        assert!(
            !code.starts_with("ODOC-"),
            "{code} squats on the rule namespace"
        );
        assert!(!published.contains(&code));
    }
}

#[test]
fn rogue_elements_outside_the_zones_are_caught() {
    // The validator used to inspect only the zones themselves, so anything
    // between or after them was invisible — including a <script> in a
    // web-type file, which D-0001 says carries no script at all.
    let src = web_minimal();
    let cases = [
        (
            "script after </main>",
            src.replace("</main>", "</main>\n<script>fetch(\"//evil\")</script>"),
        ),
        (
            "script in head",
            src.replace("</head>", "<script>alert(1)</script>\n</head>"),
        ),
        (
            "stray block in body",
            src.replace("</main>", "</main>\n<p data-odoc=\"qqqqqq\">stray</p>"),
        ),
        (
            "second main",
            src.replace("</main>", "</main>\n<main id=\"other\"></main>"),
        ),
        (
            "link in head",
            src.replace(
                "</head>",
                "<link rel=\"stylesheet\" href=\"x.css\">\n</head>",
            ),
        ),
    ];
    for (label, doc) in cases {
        assert!(
            codes(&doc).contains(&"ODOC-R001"),
            "{label} should break the §2 shell; got {:?}",
            codes(&doc)
        );
    }
}

#[test]
fn the_valid_shell_admits_comments_between_zones() {
    // §2: "Comments are permitted anywhere except inside JSON islands."
    // The rogue-element check must not mistake one for a stray element.
    let src = web_minimal()
        .replace("</head>", "<!-- a note -->\n</head>")
        .replace("<main", "<!-- another -->\n<main");
    assert_eq!(codes(&src), Vec::<&str>::new());
}

#[test]
fn statement_at_rules_are_seen_and_do_not_mask_the_next_selector() {
    // `@import url(…);` has no block. It used to merge into the following
    // prelude, hiding both itself and whatever selector came next.
    let trailing =
        web_minimal().replace("</style>", "@import url(\"https://evil/x.css\");\n</style>");
    assert_eq!(codes(&trailing), vec!["ODOC-R006"], "trailing @import");

    let masking =
        web_minimal().replace(":root {", "@charset \"utf-8\";\np { color: red }\n:root {");
    // Both the at-rule and the element selector it was hiding.
    assert_eq!(
        codes(&masking),
        vec!["ODOC-R006", "ODOC-R006"],
        "masked selector"
    );
}

#[test]
fn script_close_inside_manifest_string_is_r013_not_r005() {
    // A raw `</script>` in a JSON string truncates the island, so the JSON
    // is invalid — but the author's mistake is the unescaped `<` ODOC-R013
    // exists for, and R013's repair advice is the one that fixes the file.
    // (Owner call, 2026-07-24: R013 owns it; R005 stays out.)
    let src = web_minimal().replace("\"type\": \"web\"", "\"type\": \"web</script>x\"");
    assert_eq!(codes(&src), vec!["ODOC-R013"]);

    // A merely-forgotten closing quote also strands the island "inside a
    // string" but spills nothing after the close tag — that stays ODOC-R005,
    // because telling that author to escape `<` would be the wrong advice.
    let src = web_minimal().replace("\"type\": \"web\"", "\"type\": \"web");
    assert_eq!(codes(&src), vec!["ODOC-R005"]);
}

#[test]
fn deeply_nested_at_rules_do_not_overflow_the_stack() {
    // `validate` walks CSS iteratively; recursion here aborted the process
    // (SIGABRT), which is outside the D-0003 exit ladder entirely.
    let theme = format!("{}{}", "@media screen{".repeat(20_000), "}".repeat(20_000));
    let src = web_minimal().replace("#odoc-content {", &format!("{theme}\n#odoc-content {{"));
    let doc = Document::parse(src);
    let findings = validate::validate(&doc);
    // Nothing asserted about the findings themselves — surviving is the test.
    assert!(findings.iter().all(|f| !f.code.is_empty()));
}
