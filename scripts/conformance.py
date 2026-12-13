"""Exercise a v0.1 validator command through its public JSON interface."""
import base64
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile

SPEC = Path(__file__).resolve().parents[1] / "spec"
CORPUS = SPEC / "corpus"
WARNINGS = {"BUDGET", "UNSUPPORTED_TYPE", "UNSUPPORTED_VERSION"}
REFUSALS = {"shs9t0": "FILE_READ"}


def splice(src, zone, content):
    tag = {"theme": "style", "content": "main"}.get(zone, "script")
    start = src.index(">", src.index(f'id="odoc-{zone}"')) + 1
    end = src.index(f"</{tag}>", start)
    return (src[:start] + content + src[end:]).encode()


def embedded(spec, skeletons):
    source = iter(spec.splitlines())
    for opening in source:
        if not opening.strip().startswith("```odoc-case "):
            continue
        _, ident, kind, *args = opening.split()
        section = []
        for line in source:
            if line.strip() == "```":
                break
            section.append(line)
        else:
            raise ValueError(f"unclosed embedded case {ident}")
        if section.count(".") != 1:
            raise ValueError(f"expected one separator in {ident}")
        split = section.index(".")
        text = "\n".join(section[:split])
        lines = section[split + 1:]
        if kind == "splice":
            data = splice(skeletons[args[0]], args[1], "\n" + text + "\n")
        elif kind == "document":
            data = (text + "\n").encode()
        else:
            raise ValueError(opening)
        expected = []
        for line in lines:
            if not line.strip():
                continue
            code, pos = line.split()
            row, col = map(int, pos.split(":"))
            expected.append(dict(rule=code, line=row, col=col))
        yield ident, data, expected

def finding(f):
    for key in ("line", "column"):
        if type(f[key]) is not int or f[key] < 1:
            raise ValueError(f"invalid finding coordinate {key}")
    return f["code"], f["line"], f["column"], f["severity"]


def cases():
    skeletons = {}
    for name, pin in json.loads((CORPUS / "skeletons.json").read_bytes()).items():
        raw = (SPEC / "fixtures" / (name + ".html")).read_bytes()
        digest = base64.b64encode(hashlib.sha256(raw).digest()).decode()
        if pin != "sha256-" + digest:
            raise ValueError(f"stale skeleton pin {name}")
        skeletons[name] = raw.decode()
        yield name, raw, []
    for path in sorted(CORPUS.rglob("*.json")):
        if path.name == "skeletons.json":
            continue
        for case in json.loads(path.read_bytes()):
            if "document_base64" in case:
                data = base64.b64decode(case["document_base64"], validate=True)
            elif "document" in case:
                data = case["document"].encode()
            else:
                data = splice(skeletons[case["skeleton"]], **case["splice"])
            yield case["id"], data, case["findings"]
    spec = (SPEC / "format-v0.1.md").read_text(encoding="utf8")
    yield from embedded(spec,skeletons)

    # Independent checks on the proposed extensions and the warning exit.
    small = splice(skeletons["web-minimal"], "content", '\n<p data-odoc="short1">Hi</p>\n')
    yield "short", small, [dict(rule="BUDGET", line=1, col=1)]
    for kind in ["slides", "sheets"]:
        raw = (SPEC / "examples" / f"estuary-{kind}.html").read_bytes()
        yield kind, raw, []
        if kind == "slides":
            bad = raw.replace(b"<h1 data-odoc=", b"<p data-odoc=", 1).replace(b"</h1>", b"</p>", 1)
            at = raw.index(b'<section data-odoc=')
        else:
            bad = raw.replace(b"<td>26</td>", b"<td>999</td>", 1)
            at = raw.index(b'<main id="odoc-content">') + len(b'<main id="odoc-content">')
        yield kind + "-broken", bad, [dict(rule="ODOC-R015", line=1 + raw.count(b"\n", 0, at),
                                           col=at - raw.rfind(b"\n", 0, at))]


def run(command):
    seen = set()
    with tempfile.TemporaryDirectory() as temp:
        for ident, data, expected in cases():
            if ident in seen:
                raise ValueError(f"duplicate case {ident}")
            seen.add(ident)
            path = Path(temp, ident + ".html")
            path.write_bytes(data)
            proc = subprocess.run([*command, path], capture_output=True, timeout=30)
            reply = json.loads(proc.stdout)
            if ident in REFUSALS:
                err = reply.get("error", {})
                if (proc.returncode != 1 or reply.get("success") is not False or
                        err.get("code") != REFUSALS[ident] or "ODOC-R001" not in str(err)
                        or reply.get("data") is not None):
                    raise AssertionError((ident, reply))
                continue
            want = {(f["rule"], f["line"], f["col"],
                     "warning" if f["rule"] in WARNINGS else "error") for f in expected}
            valid = all(row[-1] == "warning" for row in want)
            actual = {finding(f) for f in reply["data"]["findings"]}
            if (actual != want or proc.returncode != int(not valid)
                    or reply["success"] is not valid or reply["data"]["valid"] is not valid):
                raise AssertionError((ident, want, actual, proc.returncode))
    if not REFUSALS.keys() <= seen or len(seen) < 48:
        raise AssertionError("incomplete corpus")
    print(f"{len(seen)} external checks passed, including {len(REFUSALS)} pre-parse refusal")


if __name__ == "__main__":
    run(sys.argv[1:] or ["opendocs", "--json", "validate"])
