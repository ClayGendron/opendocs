//! The D-0003 contract, tested against the built binary.
//!
//! These assertions are the public surface. A verb may change what it says;
//! it may not change the exit ladder, the stream split, the envelope, or
//! the promise that a pipe sees exactly `--plain`.

use assert_cmd::Command;
use std::path::{Path, PathBuf};
use std::process::Stdio;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixture(name: &str) -> String {
    repo_root()
        .join("spec/fixtures")
        .join(name)
        .to_str()
        .expect("utf-8 path")
        .to_string()
}

fn bin() -> Command {
    Command::cargo_bin("opendocs").expect("binary builds")
}

// ---- exit ladder ------------------------------------------------------

#[test]
fn success_exits_zero() {
    bin()
        .args(["outline", &fixture("web-minimal.html")])
        .assert()
        .code(0);
}

#[test]
fn rule_violations_exit_one() {
    bin()
        .args(["validate", &fixture("invalid/odoc-r009-duplicate-id.html")])
        .assert()
        .code(1);
}

#[test]
fn warnings_alone_exit_zero() {
    // D-0003's exit ladder: 0 includes warnings. The warning anchor's
    // README row says it pins "exit 0" — this is the assertion that
    // makes that row literally true (S-0004 review).
    let out = bin()
        .args([
            "validate",
            &fixture("invalid/odoc-warn-unsupported-type.html"),
        ])
        .output()
        .expect("runs");
    assert_eq!(out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&out.stdout).contains("UNSUPPORTED_TYPE"));
}

#[test]
fn unknown_subcommand_is_a_usage_error_exiting_two() {
    let out = bin().arg("bogus").output().expect("runs");
    assert_eq!(out.status.code(), Some(2));
    assert!(
        out.stdout.is_empty(),
        "usage errors must not write to stdout"
    );
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("unrecognized subcommand"),
        "clap's diagnostic belongs on stderr"
    );
}

#[test]
fn missing_required_operand_is_a_usage_error() {
    bin().arg("outline").assert().code(2);
}

#[test]
fn bad_flag_value_is_a_usage_error_listing_valid_values() {
    let out = bin()
        .args(["read", &fixture("web-minimal.html"), "--as", "yaml"])
        .output()
        .expect("runs");
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("markdown"), "should name the valid values");
}

#[test]
fn help_and_version_exit_zero() {
    bin().arg("--help").assert().code(0);
    bin().arg("--version").assert().code(0);
}

#[test]
fn unreadable_file_is_an_error_not_a_usage_error() {
    bin()
        .args(["read", "/definitely/not/here.html"])
        .assert()
        .code(1);
}

// ---- stream discipline ------------------------------------------------

#[test]
fn data_goes_to_stdout_diagnostics_to_stderr() {
    let out = bin()
        .args([
            "validate",
            &fixture("invalid/odoc-r008-bad-id-form.html"),
            "--plain",
        ])
        .output()
        .expect("runs");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);

    assert!(stdout.contains("ODOC-R008"), "findings are data");
    assert!(stderr.contains("error:"), "the summary is a diagnostic");
    assert!(
        !stdout.contains("error:"),
        "stdout must carry no diagnostics"
    );
}

#[test]
fn quiet_suppresses_warnings_but_not_data() {
    // Needs a document that actually warns, or the test proves nothing.
    // A content zone that is almost entirely markup breaches §11’s 2×
    // markup-ratio ceiling, which `validate` reports as a warning at
    // exit 0 (a budget breach is a project tripwire, not a file error).
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("opendocs-warns-fixture.html");
    std::fs::write(&path, ratio_breaching_document()).expect("write temp fixture");
    let file = path.to_str().expect("utf-8 path");

    let loud = bin().args(["validate", file]).output().expect("runs");
    assert_eq!(loud.status.code(), Some(0), "a warning is still success");
    let stderr = String::from_utf8_lossy(&loud.stderr);
    assert!(
        stderr.contains("warning") && stderr.contains("BUDGET"),
        "expected a budget warning on stderr, got: {stderr:?}"
    );

    let quiet = bin()
        .args(["validate", file, "--quiet"])
        .output()
        .expect("runs");
    assert_eq!(quiet.status.code(), Some(0));
    assert!(
        quiet.stderr.is_empty(),
        "--quiet must silence warnings, got: {:?}",
        String::from_utf8_lossy(&quiet.stderr)
    );
    assert_eq!(
        quiet.stdout, loud.stdout,
        "--quiet must not change the data on stdout"
    );

    let _ = std::fs::remove_file(&path);
}

/// Valid in every rule, but structurally almost all markup: many blocks
/// carrying one character of text each.
fn ratio_breaching_document() -> String {
    let blocks: String = (0..40)
        .map(|i| format!("<p data-odoc=\"{}\">x</p>\n", six_char_id(i)))
        .collect();
    document_with(&blocks)
}

// ---- --json: exactly one envelope -------------------------------------

fn parse_one_value(bytes: &[u8]) -> serde_json::Value {
    let text = String::from_utf8(bytes.to_vec()).expect("utf-8");
    let mut de = serde_json::Deserializer::from_str(&text).into_iter::<serde_json::Value>();
    let first = de
        .next()
        .expect("at least one JSON value")
        .expect("valid JSON");
    assert!(
        de.next().is_none(),
        "--json must emit exactly one JSON value, got more"
    );
    first
}

#[test]
fn json_success_is_one_envelope() {
    let out = bin()
        .args(["outline", &fixture("web-article.html"), "--json"])
        .output()
        .expect("runs");
    let v = parse_one_value(&out.stdout);
    assert_eq!(v["success"], serde_json::json!(true));
    assert!(v["data"]["blocks"].is_array());
    assert!(v["warnings"].is_array());
    assert!(v.get("error").is_none());
    assert!(out.stderr.is_empty(), "--json keeps stderr silent");
}

#[test]
fn json_error_is_also_one_envelope() {
    let out = bin()
        .args(["read", "/definitely/not/here.html", "--json"])
        .output()
        .expect("runs");
    assert_eq!(out.status.code(), Some(1));
    let v = parse_one_value(&out.stdout);
    assert_eq!(v["success"], serde_json::json!(false));
    assert_eq!(v["error"]["code"], serde_json::json!("FILE_READ"));
    assert!(v["error"]["suggestion"].is_string());
}

#[test]
fn json_usage_error_still_produces_an_envelope() {
    let out = bin().args(["bogus", "--json"]).output().expect("runs");
    assert_eq!(out.status.code(), Some(2));
    let v = parse_one_value(&out.stdout);
    assert_eq!(v["success"], serde_json::json!(false));
    assert_eq!(v["error"]["code"], serde_json::json!("USAGE"));
}

#[test]
fn json_validate_carries_findings_alongside_the_error() {
    // The reason data and error are not exclusive: an agent that ran
    // validate needs the rule ids, not just a failure.
    let out = bin()
        .args([
            "validate",
            &fixture("invalid/odoc-r015-disallowed-element.html"),
            "--json",
        ])
        .output()
        .expect("runs");
    assert_eq!(out.status.code(), Some(1));
    let v = parse_one_value(&out.stdout);
    assert_eq!(v["success"], serde_json::json!(false));
    assert_eq!(v["data"]["valid"], serde_json::json!(false));
    assert_eq!(
        v["data"]["findings"][0]["code"],
        serde_json::json!("ODOC-R015")
    );
    assert_eq!(v["error"]["code"], serde_json::json!("INVALID_DOCUMENT"));
}

#[test]
fn json_is_immune_to_color_flags() {
    for color in ["always", "never", "auto"] {
        let out = bin()
            .args([
                "outline",
                &fixture("web-minimal.html"),
                "--json",
                "--color",
                color,
            ])
            .output()
            .expect("runs");
        let text = String::from_utf8(out.stdout).expect("utf-8");
        assert!(
            !text.contains('\x1b'),
            "--json must never carry escape sequences (--color {color})"
        );
        serde_json::from_str::<serde_json::Value>(&text).expect("still valid JSON");
    }
}

// ---- piped output equals --plain --------------------------------------

#[test]
fn piped_output_is_byte_identical_to_plain() {
    for args in [
        vec!["outline", "web-article.html"],
        vec!["read", "web-article.html"],
        vec!["validate", "invalid/odoc-r012-inline-style.html"],
    ] {
        let path = fixture(args[1]);
        let piped = bin().args([args[0], &path]).output().expect("runs");
        let plain = bin()
            .args([args[0], &path, "--plain"])
            .output()
            .expect("runs");
        assert_eq!(
            piped.stdout, plain.stdout,
            "`{} <fixture>` piped must equal --plain",
            args[0]
        );
    }
}

#[test]
fn no_color_env_is_honored() {
    let out = bin()
        .args(["validate", &fixture("invalid/odoc-r007-missing-id.html")])
        .env("NO_COLOR", "1")
        .output()
        .expect("runs");
    let all = [out.stdout, out.stderr].concat();
    assert!(
        !String::from_utf8_lossy(&all).contains('\x1b'),
        "NO_COLOR must suppress every escape sequence"
    );
}

// ---- SIGPIPE is success ----------------------------------------------

#[test]
fn broken_pipe_exits_zero() {
    // The output has to exceed the OS pipe buffer, or the write never fails
    // and the test proves nothing.
    let big = big_document(4000);
    let dir = tempfile::tempdir().unwrap();
    let tmp = dir.path().join("opendocs-sigpipe-fixture.html");
    std::fs::write(&tmp, big).expect("write temp fixture");

    let exe = assert_cmd::cargo::cargo_bin("opendocs");
    let mut child = std::process::Command::new(&exe)
        .args(["outline", tmp.to_str().expect("utf-8 path"), "--plain"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawns");

    // Read one line, then drop the pipe — the `| head -1` case.
    {
        use std::io::{BufRead, BufReader};
        let stdout = child.stdout.take().expect("piped stdout");
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        reader.read_line(&mut line).expect("reads a line");
        assert!(line.contains(&six_char_id(0)), "got: {line:?}");
    }

    let status = child.wait().expect("waits");
    assert_eq!(
        status.code(),
        Some(0),
        "a closed downstream pipe is success, not failure"
    );

    let _ = std::fs::remove_file(&tmp);
}

/// A valid web-type document with `count` paragraphs.
fn big_document(count: usize) -> String {
    let blocks: String = (0..count)
        .map(|i| {
            format!(
                "<p data-odoc=\"{}\">Paragraph {i} exists to overflow the pipe buffer.</p>\n",
                six_char_id(i)
            )
        })
        .collect();
    document_with(&blocks)
}

/// A conforming `data-odoc`: exactly 6 characters of `[a-z0-9]` (ODOC-R008).
/// Zero-padding a decimal counter silently produces 7 characters past 999,
/// which would make the generated document invalid — and the test would
/// then be measuring the wrong thing.
fn six_char_id(n: usize) -> String {
    const ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
    let mut n = n;
    let mut id = [b'a'; 6];
    for slot in id.iter_mut().rev() {
        *slot = ALPHABET[n % ALPHABET.len()];
        n /= ALPHABET.len();
    }
    String::from_utf8(id.to_vec()).expect("ascii")
}

/// Wrap content in the minimal valid web-type shell.
fn document_with(content: &str) -> String {
    let template = std::fs::read_to_string(repo_root().join("spec/fixtures/web-minimal.html"))
        .expect("template fixture");
    let start = template
        .find("<main id=\"odoc-content\">")
        .expect("content zone");
    let inner_start = start + "<main id=\"odoc-content\">\n".len();
    let inner_end = template.find("</main>").expect("content end");
    format!(
        "{}{}{}",
        &template[..inner_start],
        content,
        &template[inner_end..]
    )
}

/// Undecodable bytes stay FILE_READ (a rule finding would invent a
/// location), but the suggestion names ODOC-R001 so the rule connection is
/// visible. (Owner call, 2026-07-24.)
#[test]
fn non_utf8_file_is_file_read_with_the_rule_hint() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("opendocs-non-utf8.html");
    std::fs::write(&path, [0xFF, 0xFE, 0x3C, 0x70, 0x80]).expect("write");

    let out = bin()
        .args(["validate", path.to_str().expect("utf8 path"), "--json"])
        .output()
        .expect("runs");

    assert_eq!(out.status.code(), Some(1));
    let v = parse_one_value(&out.stdout);
    assert_eq!(v["error"]["code"], "FILE_READ");
    let suggestion = v["error"]["suggestion"].as_str().expect("suggestion");
    assert!(suggestion.contains("ODOC-R001"), "got: {suggestion}");
}

/// The parser caps the block tree at MAX_NESTING_DEPTH (the process can
/// never SIGABRT), and the CLI reports the truncated model as an error on
/// the D-0003 ladder rather than emitting output derived from it.
#[test]
fn pathological_nesting_is_an_error_not_a_crash() {
    let deep = format!(
        "{}<p data-odoc=\"zzzzzz\">bottom</p>{}",
        "<blockquote data-odoc=\"aaaaaa\">".repeat(400),
        "</blockquote>".repeat(400),
    );
    let out = bin()
        .args(["outline", "-", "--json"])
        .write_stdin(document_with(&deep))
        .output()
        .expect("runs");

    assert_eq!(out.status.code(), Some(1), "exit 1, not a signal");
    let v = parse_one_value(&out.stdout);
    assert_eq!(v["error"]["code"], "NESTING_TOO_DEEP");
}

#[test]
fn generated_ids_are_conforming() {
    // The generators above must not quietly emit invalid documents.
    for n in [0usize, 1, 999, 1000, 46_655, 46_656] {
        let id = six_char_id(n);
        assert_eq!(id.len(), 6, "{n} produced {id:?}");
        assert!(
            id.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()),
            "{n} produced {id:?}"
        );
    }
    assert_ne!(six_char_id(0), six_char_id(1));
}

// ---- operands ---------------------------------------------------------

#[test]
fn dash_reads_stdin() {
    let src = std::fs::read_to_string(repo_root().join("spec/fixtures/web-minimal.html"))
        .expect("fixture");
    let out = bin()
        .args(["read", "-"])
        .write_stdin(src)
        .output()
        .expect("runs");
    assert_eq!(out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("Hello, opendocs."));
}

#[test]
fn double_dash_ends_options() {
    // A file literally named `--plain` must be treated as an operand.
    let out = bin()
        .args(["read", "--", "--plain"])
        .output()
        .expect("runs");
    assert_eq!(out.status.code(), Some(1), "should try to open the file");
    assert!(String::from_utf8_lossy(&out.stderr).contains("--plain"));
}
