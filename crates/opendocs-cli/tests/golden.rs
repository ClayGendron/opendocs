//! Golden-file tests: one expected stdout per (verb, fixture).
//!
//! Regenerate with `UPDATE_GOLDEN=1 cargo test -p opendocs-cli`. Review the
//! diff before committing — these files are the record of what the verbs
//! actually promise, so an unexplained change to one is the finding.

use assert_cmd::Command;
use std::path::{Path, PathBuf};

const VALID: [&str; 3] = ["web-minimal", "web-article", "doc-minimal"];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixture(name: &str) -> PathBuf {
    repo_root()
        .join("spec/fixtures")
        .join(format!("{name}.html"))
}

fn golden_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(name)
}

/// Compare against the recorded golden, or rewrite it under UPDATE_GOLDEN.
fn assert_golden(name: &str, actual: &str) {
    let path = golden_path(name);
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::create_dir_all(path.parent().expect("golden dir")).expect("create golden dir");
        std::fs::write(&path, actual).expect("write golden");
        return;
    }
    let expected = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "missing golden {}: {e}\nrerun with UPDATE_GOLDEN=1 to record it",
            path.display()
        )
    });
    assert_eq!(actual, expected, "output drifted from {}", path.display());
}

fn run(args: &[&str]) -> String {
    let out = Command::cargo_bin("opendocs")
        .expect("binary builds")
        .args(args)
        .output()
        .expect("runs");
    String::from_utf8(out.stdout).expect("stdout is utf-8")
}

#[test]
fn outline_golden_per_valid_fixture() {
    for name in VALID {
        let path = fixture(name);
        let actual = run(&["outline", path.to_str().expect("utf-8 path"), "--plain"]);
        assert_golden(&format!("outline-{name}.txt"), &actual);
    }
}

#[test]
fn read_markdown_golden_per_valid_fixture() {
    for name in VALID {
        let path = fixture(name);
        let actual = run(&["read", path.to_str().expect("utf-8 path")]);
        assert_golden(&format!("read-{name}.md"), &actual);
    }
}

#[test]
fn validate_golden_per_invalid_fixture() {
    let dir = repo_root().join("spec/fixtures/invalid");
    let mut entries: Vec<PathBuf> = std::fs::read_dir(&dir)
        .expect("invalid fixtures")
        .map(|e| e.expect("entry").path())
        .filter(|p| p.extension().is_some_and(|e| e == "html"))
        .collect();
    entries.sort();

    for path in entries {
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .expect("stem")
            .to_string();
        // The absolute fixture path would embed this machine's layout in the
        // golden; run from the repo root so the recorded path is stable.
        let rel = format!("spec/fixtures/invalid/{stem}.html");
        let out = Command::cargo_bin("opendocs")
            .expect("binary builds")
            .current_dir(repo_root())
            .args(["validate", &rel, "--plain"])
            .output()
            .expect("runs");
        let actual = String::from_utf8(out.stdout).expect("stdout is utf-8");
        assert_golden(&format!("validate-{stem}.txt"), &actual);
    }
}

#[test]
fn read_json_golden() {
    // The block tree is a public shape; pin it.
    let path = fixture("web-minimal");
    let actual = run(&["read", path.to_str().expect("utf-8 path"), "--as", "json"]);
    assert_golden("read-web-minimal.json", &actual);
}

#[test]
fn read_html_is_the_content_zone_byte_for_byte() {
    for name in VALID {
        let path = fixture(name);
        let actual = run(&["read", path.to_str().expect("utf-8 path"), "--as", "html"]);
        let src = std::fs::read_to_string(&path).expect("fixture reads");
        // Only the framing newlines may differ (see verbs::read::html), so
        // compare against the stored bytes with exactly those removed —
        // not with both sides trimmed, which would hide real drift.
        let start = src
            .find("<main id=\"odoc-content\">\n")
            .expect("content zone");
        let inner_start = start + "<main id=\"odoc-content\">\n".len();
        let inner_end = src.find("\n</main>").expect("content end");
        assert_eq!(
            actual,
            format!("{}\n", &src[inner_start..inner_end]),
            "{name}: --as html must reproduce the stored content zone exactly"
        );
    }
}
