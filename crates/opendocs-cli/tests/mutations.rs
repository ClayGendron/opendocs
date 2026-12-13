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
