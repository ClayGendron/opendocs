"""Measure a disposable Linux package and exercise its actual window under Xvfb."""

import argparse
from contextlib import contextmanager
import json
from pathlib import Path
import shutil
import subprocess as sp
import sys
import tempfile
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
CLI = ROOT / "target/debug/opendocs"


def run(*args):
    return sp.check_output(args, timeout=30)


def package(tmp, binary):
    stage = tmp / "stage"
    dest = Path("usr/bin/opendocs-gpui")
    (stage / "DEBIAN").mkdir(parents=True)
    (stage / dest).parent.mkdir(parents=True)
    shutil.copy(binary, stage / dest)
    (stage / "DEBIAN/control").write_text(
        "Package: opendocs-gpui-probe\nVersion: 0.1.0\nArchitecture: amd64\n"
        "Maintainer: opendocs contributors\n"
        "Description: Temporary package for measuring the native experiment\n"
    )
    # Keep the package layout independent of the caller's umask.
    for path in [stage, stage / "DEBIAN", stage / "usr", stage / dest.parent, stage / dest]:
        path.chmod(0o755)
    (stage / "DEBIAN/control").chmod(0o644)
    deb = tmp / "probe.deb"
    run("env", "SOURCE_DATE_EPOCH=1", "dpkg-deb", "--root-owner-group",
        "-Zxz", "-z9", "--build", stage, deb)
    size = deb.stat().st_size
    print(f"ELF {binary.stat().st_size:,} bytes, DEB {size:,} bytes, "
          f"delta from cap {size - 5_000_000:+,} bytes", flush=True)
    run("dpkg-deb", "--extract", deb, tmp / "payload")
    extracted = tmp / "payload" / dest
    if extracted.read_bytes() != binary.read_bytes():
        raise RuntimeError("DEB changed the executable")
    return extracted


def key(*keys):
    run("xdotool", "key", "--delay", "60", *keys)


def wait_for(check, description):
    deadline = time.monotonic() + 15
    while time.monotonic() < deadline:
        if check():
            return
        time.sleep(0.025)
    raise RuntimeError(f"Timed out waiting for {description}")


@contextmanager
def window(binary, file):
    start = time.monotonic()
    process = sp.Popen([binary, file])
    try:
        win = run("xdotool", "search", "--onlyvisible", "--sync", "--name",
                  "^OpenDocs GPUI Probe$").splitlines()[0].decode()
        run("xdotool", "windowfocus", "--sync", win)
        # A newly mapped X11 window can still be blank. Sample a reduced frame.
        wait_for(lambda: len(set(run("import", "-silent", "-window", win, "-resize",
                                      "32x32", "-depth", "8", "RGB:-"))) > 16, "paint")
        ms = round(1000 * (time.monotonic() - start))
        time.sleep(0.5)
        rss = run("ps", "-o", "rss=", "-p", str(process.pid)).decode().strip()
        print(f"{file.name} observed paint {ms} ms, RSS {rss} KiB", flush=True)
        yield win
        key("ctrl+q")
        if process.wait(timeout=5):
            raise RuntimeError("Unexpected exit")
    finally:
        if process.poll() is None:
            process.kill()
            process.wait()


def replace(value):
    key("ctrl+a")
    run("xdotool", "type", "--delay", "50", value)
    key("ctrl+s")


def blocks(file):
    return json.loads(run(CLI, "--json", "outline", file))["data"]["blocks"]


def test_windows(binary, tmp, capture):
    for name in ["fixtures/web-minimal", "fixtures/doc-minimal", "examples/estuary-slides"]:
        file = tmp / (Path(name).name + ".html")
        shutil.copyfile(ROOT / "spec" / (name + ".html"), file)
        expected = blocks(file)
        target = expected[0]["children"][1] if name.endswith("slides") else expected[0]
        target["text"] = "field observations"
        with window(binary, file) as win:
            if capture and name.endswith("slides"):
                with capture.open("xb") as out:
                    out.write(run("import", "-silent", "-window", win, "png:-"))
            if name.endswith("slides"):
                before = file.read_bytes()
                key("x", "ctrl+q")
                time.sleep(0.25)
                focus = run("xdotool", "getwindowfocus").strip()
                if file.read_bytes() != before or focus != win.encode():
                    raise RuntimeError("Quit wrote or closed an unsaved draft")
                key("Escape", "Down")
            replace("field observations")
            wait_for(lambda: b">field observations<" in file.read_bytes(), "text save")
        run(CLI, "validate", file)
        run(binary, "--inspect", file)
        if blocks(file) != expected:
            raise RuntimeError(f"Wrong edit or changed identity in {name}")

    book = tmp / "book.html"
    run(CLI, "create", book, "--type", "sheet", "--title", "Book")

    def cells():
        return json.loads(run(CLI, "--json", "get", book, "A1:B1"))["data"]

    with window(binary, book):
        replace("2")
        wait_for(lambda: cells()["inputs"][0][0] == "2", "A1")
        key("Down")
        replace("=A1+3")
        wait_for(lambda: cells()["values"] == [["2", "5"]], "B1")
        key("Up")
        replace("9")
        wait_for(lambda: cells()["values"] == [["9", "12"]], "recalculation")
    run(CLI, "validate", book)
    if cells()["inputs"] != [["9", "=A1+3"]]:
        raise RuntimeError("Formula changed")
    print("Four native save paths passed")

    # Populate every row to distinguish a large model from one distant cell.
    large = tmp / "large.html"
    matrix = tmp / "rows.json"
    matrix.write_text(json.dumps([[str(i), f"=A{i}*2"] for i in range(1, 10001)]))
    run(CLI, "create", large, "--type", "sheet", "--title", "Field study")
    run(CLI, "set-range", large, "A1:B10000", "--input", matrix)
    with window(binary, large):
        key("ctrl+End")
        replace("=A10000+1")
        wait_for(lambda: b"=A10000+1" in large.read_bytes(), "last cell save")
    result = json.loads(run(CLI, "--json", "get", large, "B10000"))["data"]
    if result["values"] != [["10001"]]:
        raise RuntimeError(f"Wrong last cell result {result}")
    print("Jump, edit and recalculate in a 20,000-cell sheet passed")


def private_display():
    capture = Path(sys.argv[3]) if sys.argv[3] else None
    test_windows(Path(sys.argv[1]), Path(sys.argv[2]), capture)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=HERE / "target/release/opendocs-gpui")
    parser.add_argument("--capture", type=Path, help="New PNG path for the deck window")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as folder:
        payload = package(Path(folder), args.binary)
        # Always send keys in a private X server. Never use the caller's display.
        cmd = ["xvfb-run", "-a", "-s", "-screen 0 1440x1000x24 -nolisten tcp",
               "dbus-run-session", "--", "env", "-u", "WAYLAND_DISPLAY",
               sys.executable, "-c", "import measure; measure.private_display()",
               payload, folder, args.capture.resolve() if args.capture else ""]
        sp.run(cmd, cwd=HERE, check=True, timeout=180)
