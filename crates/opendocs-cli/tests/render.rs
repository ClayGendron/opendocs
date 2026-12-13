use assert_cmd::Command;
use serde_json::Value;
#[test]
fn missing_browser_is_explicit_and_never_creates_an_image() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("missing.png");
    let run = || {
        let mut c = Command::new(assert_cmd::cargo::cargo_bin!("opendocs"));
        c.env("OPENDOCS_BROWSER", dir.path().join("absent"))
            .args(["render", "../../spec/fixtures/web-minimal.html", "--out"])
            .arg(&out);
        c
    };
    let a = run().arg("--json").assert().success();
    let json: Value = serde_json::from_slice(&a.get_output().stdout).unwrap();
    assert_eq!(json["data"]["captured"], false);
    assert_eq!(json["data"]["status"], "not visually verified");
    assert_eq!(json["warnings"][0]["code"], "NO_CAPTURE");
    run()
        .assert()
        .success()
        .stdout(predicates::str::contains("not visually verified"));
    run().arg("--fail-on-warning").assert().code(1);
    assert!(!out.exists());
}
#[test]
fn instructions_travel_with_the_file_and_agent() {
    for s in [
        include_str!("../../../AGENTS.md"),
        include_str!("../../../skills/opendocs/SKILL.md"),
        include_str!("../../../spec/fixtures/doc-minimal.html"),
        include_str!("../../../spec/fixtures/web-minimal.html"),
        include_str!("../../../spec/fixtures/web-article.html"),
    ] {
        for word in ["validate", "render", "inspect", "NOT delivery"] {
            assert!(s.contains(word), "{word}")
        }
    }
}
