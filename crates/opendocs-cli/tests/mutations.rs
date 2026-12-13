use assert_cmd::Command;
use serde_json::{Value, json};
use std::{fs, time::Duration};

fn bin() -> Command {
    Command::new(assert_cmd::cargo::cargo_bin!("opendocs"))
}
fn run(args: &[&str], code: i32) -> Value {
    let a = bin().arg("--json").args(args).assert().code(code);
    let v: Value = serde_json::from_slice(&a.get_output().stdout).unwrap();
    assert_eq!(v["success"], code == 0);
    v
}
#[test]
fn round_trip_and_rollback() {
    for kind in ["web", "doc"] {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("a file.html");
        let f = p.to_str().unwrap();
        let create = ["create", f, "--type", kind, "--title", "A & <B>"];

        let h = run(&create, 0)["data"]["ids"][0]
            .as_str()
            .unwrap()
            .to_owned();
        assert_eq!(run(&["outline", f], 0)["data"]["type"], kind);
        assert_eq!(run(&create, 1)["error"]["code"], "FILE_EXISTS");
        let id = run(&["insert", f, "--after", &h, "--text", "first draft"], 0)["data"]["ids"][0]
            .as_str()
            .unwrap()
            .to_owned();
        assert_ne!(h, id);
        let read = || fs::read_to_string(f).unwrap();
        let before = read();
        run(&["edit", f, &id, "--text", "<🦀> &"], 0);
        assert_eq!(read(), before.replace("first draft", "&lt;🦀&gt; &amp;"));
        run(&["restyle", f, &id, "--token", "odoc-note"], 0);
        run(&["move", f, &id, "--before", &h], 0);
        assert!(read().contains(&format!(
            "<p data-odoc=\"{id}\" class=\"odoc-note\">&lt;🦀&gt; &amp;</p>\n<h1 data-odoc=\"{h}\""
        )));
        let snapshot = read();
        let bad = json!([{"op":"edit","id":h,"text":"oops"},{"op":"restyle","id":id,"token":"odoc-absent"}]);
        assert_eq!(
            run(&["batch", f, "--ops", &bad.to_string()], 1)["error"]["code"],
            "UNKNOWN_STYLE"
        );
        run(&["remove", f, "p"], 2);
        run(&["remove", f, &id, "--dry-run"], 0);
        run(&["edit", f, &id, "--text", "x", "--fail-on-warning"], 1);
        assert_eq!(read(), snapshot);
        let ok = json!([{"op":"edit","id":h,"text":"final"},{"op":"move","id":id,"after":h}]);
        assert_eq!(
            run(&["batch", f, "--ops", &ok.to_string()], 0)["data"]["ids"],
            json!([h, id])
        );
        assert!(read().contains(">final</h1>\n<p"));
        run(&["remove", f, &id], 0);
        assert!(!read().contains(&format!("data-odoc=\"{id}\"")));
        run(&["validate", f], 0);
    }
}
#[test]
fn lock_survives_rename_and_writers_time_out() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("report.html");
    let f = p.to_str().unwrap();
    let id = run(&["create", f, "--title", "Hi"], 0)["data"]["ids"][0]
        .as_str()
        .unwrap()
        .to_owned();
    let lock = fs::OpenOptions::new()
        .write(true)
        .open(dir.path().join(".report.html.odoc-lock"))
        .unwrap();
    fs2::FileExt::lock_exclusive(&lock).unwrap();
    let start = std::time::Instant::now();
    let busy = run(&["edit", f, &id, "--text", "wrong", "--timeout", "20"], 3);
    assert!(start.elapsed() >= Duration::from_millis(19));
    assert_eq!(busy["error"]["code"], "file_locked");
    assert!(
        busy["error"]["suggestion"]
            .as_str()
            .unwrap()
            .contains("--timeout")
    );
    assert!(fs::read_to_string(f).unwrap().contains(">Hi</h1>"));
    drop(lock);
    run(&["edit", f, &id, "--text", "ok"], 0);
}
#[test]
fn filter_and_aside() {
    let src = include_str!("../../../spec/fixtures/web-minimal.html");
    let args = ["edit", "-", "a7k2mq", "--text", "π", "--json"];
    let result = bin().args(args).write_stdin(src).assert().success();
    let out = result.get_output();
    assert!(String::from_utf8_lossy(&out.stdout).contains(">π</p>"));
    assert_eq!(
        serde_json::from_slice::<Value>(&out.stderr).unwrap()["data"]["ids"],
        json!(["a7k2mq"])
    );
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("copy.html");
    bin()
        .args(args)
        .arg("-o")
        .arg(&p)
        .write_stdin(src)
        .assert()
        .success();
    assert_eq!(fs::read(p).unwrap(), out.stdout);
}

#[test]
fn scanner_identity_comments_and_attribute_bytes() {
    let src = include_str!("../../../spec/fixtures/web-article.html")
        .replace("v8t2ne\" class", "v8t2n&#101;\"\n  class")
        .replace("A century", "<!--annotation-->A century");
    let edited = bin()
        .args(["restyle", "-", "v8t2ne", "--token", "odoc-note"])
        .write_stdin(src.clone())
        .assert()
        .success();
    assert_eq!(
        edited.get_output().stdout,
        src.replace("class=\"odoc-lead\"", "class=\"odoc-note\"")
            .as_bytes()
    );
    let edit = bin()
        .args(["edit", "-", "v8t2ne", "--text", "été"])
        .write_stdin(src)
        .assert()
        .success();
    assert!(
        String::from_utf8_lossy(&edit.get_output().stdout).contains(">été<!--annotation--></p>")
    );
}

#[test]
fn refuse_aliases_and_lock_both_paths() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("in.html");
    fs::write(&p, include_str!("../../../spec/fixtures/web-minimal.html")).unwrap();
    let f = p.to_str().unwrap();
    let out = dir.path().join("out.html");
    let side = dir.path().join(".out.html.odoc-lock");
    let lock = fs::File::create(&side).unwrap();
    fs2::FileExt::lock_exclusive(&lock).unwrap();
    run(&["remove", f, "a7k2mq", "-o", out.to_str().unwrap()], 3);
    run(
        &["remove", f, "a7k2mq", "-o", &format!("{}/", side.display())],
        1,
    );
    assert!(!out.exists());
    assert_eq!(side.metadata().unwrap().len(), 0);
}

#[test]
fn stale_editor_snapshot_and_batch_bounds() {
    use opendocs_core::mutation::{Change, Op, Options, save, transform};
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("in.html");
    let src = include_str!("../../../spec/fixtures/web-minimal.html");
    fs::write(&p, src).unwrap();
    let make = |n| {
        Change::Batch(vec![
            Op::Edit {
                id: "a7k2mq".into(),
                text: "new".into()
            };
            n
        ])
    };
    let err = save(
        p.to_str().unwrap(),
        None,
        None,
        make(1),
        Options {
            expected: Some("old"),
            ..Default::default()
        },
    )
    .err()
    .unwrap();
    assert_eq!(err.payload.code, "STALE_DOCUMENT");
    assert_eq!(fs::read_to_string(p).unwrap(), src);
    for n in [0, 257] {
        assert_eq!(
            transform(src.into(), make(n)).err().unwrap().payload.code,
            "BATCH_SIZE"
        );
    }
    assert_eq!(transform(src.into(), make(256)).unwrap().0.ids.len(), 256);
}

#[test]
fn receipt_terminators_filter_usage_and_strict_validation() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("test.html");
    fs::write(&p, include_str!("../../../spec/fixtures/web-article.html")).unwrap();
    let f = p.to_str().unwrap();
    let args = [
        "batch",
        f,
        "--ops",
        r#"[{"op":"remove","id":"v8t2ne"},{"op":"remove","id":"m3q7ka"}]"#,
        "--dry-run",
    ];
    bin()
        .args(args)
        .assert()
        .success()
        .stdout("v8t2ne\nm3q7ka\n");
    bin()
        .args(args)
        .arg("-0")
        .assert()
        .success()
        .stdout("v8t2ne\0m3q7ka\0");
    bin()
        .args(["edit", "-", "--json"])
        .assert()
        .code(2)
        .stdout("")
        .stderr(predicates::str::contains("USAGE"));
    fs::write(
        &p,
        include_str!("../../../spec/fixtures/invalid/odoc-warn-unsupported-type.html"),
    )
    .unwrap();
    assert_eq!(
        run(&["validate", f, "--fail-on-warning"], 1)["error"]["code"],
        "WARNINGS"
    );
}

#[test]
fn subtree_moves_preserve_descendants_and_nested_batches_fail() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("report.html");
    let src = include_str!("../../../spec/fixtures/web-article.html");
    fs::write(&p, src).unwrap();
    let f = p.to_str().unwrap();
    for child in [
        json!({"op":"edit","id":"u2kr8d","text":"hello"}),
        json!({"op":"insert","before":"u2kr8d","text":"hello","tag":"p"}),
    ] {
        let parent = json!({"op":"remove","id":"q9zf3b"});
        for ops in [json!([child, parent]), json!([parent, child])] {
            assert_eq!(
                run(&["batch", f, "--ops", &ops.to_string()], 1)["error"]["code"],
                "ODOC-R016"
            );
        }
    }
    assert_eq!(
        run(&["edit", f, "q9zf3b", "--text", "lost"], 1)["error"]["code"],
        "NOT_TEXT"
    );
    assert_eq!(fs::read_to_string(f).unwrap(), src);
    let subtree = &src[src.find("<blockquote").unwrap()..src.find("</blockquote>").unwrap() + 13];
    run(&["move", f, "q9zf3b", "--before", "m3q7ka"], 0);
    assert!(
        fs::read_to_string(f)
            .unwrap()
            .contains(&format!("{subtree}\n<h1"))
    );
    run(&["remove", f, "q9zf3b"], 0);
    assert!(!fs::read_to_string(f).unwrap().contains("u2kr8d"));
}

#[test]
fn option_order_cannot_redirect_usage_into_the_document() {
    for args in [
        vec!["edit", "--json", "-"],
        vec!["edit", "--json", "--bogus", "-"],
        vec![
            "edit",
            "--json",
            "report.html",
            "--timeout",
            "-1",
            "-o",
            "-",
        ],
        vec!["edit", "--json", "report.html", "--unknown", "-no=-"],
        vec!["edit", "--json", "--timeout", "x", "-"],
        vec!["edit", "--json", "-", "--timeout", "x"],
        vec!["create", "--json", "--type", "unknown", "-"],
        vec!["--json", "--color", "unknown", "edit", "file", "-o-"],
        vec!["edit", "file", "--output=-", "--json"],
        vec!["edit", "file", "-o", "-", "--json"],
    ] {
        bin()
            .args(args)
            .assert()
            .code(2)
            .stdout("")
            .stderr(predicates::str::contains("USAGE"));
    }
}

#[test]
fn usage_keeps_json_on_stdout_for_file_outputs_and_literal_dash_text() {
    for args in [
        vec!["edit", "--json", "file", "--text", "-"],
        vec!["edit", "--json", "-", "--unknown", "-o", "other.html"],
        vec!["edit", "--json", "file", "--", "-", "--output=-"],
    ] {
        bin()
            .args(args)
            .assert()
            .code(2)
            .stderr("")
            .stdout(predicates::str::contains("USAGE"));
    }
}
