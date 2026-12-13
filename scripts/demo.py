"""A deterministic agent driving opendocs over the real MCP stdio transport."""
import argparse
import asyncio
import json
from pathlib import Path
import shutil
import subprocess
import webbrowser

from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client


async def build(root, binary, require_capture):
    report = "report.html"
    params = StdioServerParameters(command=binary, args=["mcp"], cwd=root)
    async with stdio_client(params) as (reader, writer), ClientSession(reader, writer) as client:
        await client.initialize()

        async def call(verb, *args):
            result = await client.call_tool("opendocs", {"command": [verb, report, *args]})
            body = json.loads(result.content[0].text)
            if result.isError or not body["success"]:
                raise RuntimeError(body["error"])
            for warning in body.get("warnings", []):
                print("Warning:", warning["code"], warning.get("message", ""))
            return body["data"]

        def git(*args):
            return subprocess.check_output(["git", *args], cwd=root, text=True)

        title = await call("create", "--type", "doc", "--title", "Estuary field notes")
        last = title["ids"][0]
        for tag, text in [
            ("h2", "Morning survey"),
            ("p", "We counted 18 nesting pairs along the north bank at low tide."),
            ("h2", "Next visit"),
            ("p", "Repeat the count from the footbridge on Friday morning. Bring the tide chart."),
        ]:
            last = (await call("insert", "--after", last, "--tag", tag, "--text", text))["ids"][0]

        git("init", "-q")
        git("add", "--", report)
        target = (await call("outline"))["blocks"][2]["id"]
        updated = "We counted 21 nesting pairs along the north bank at low tide."
        await call("edit", target, "--text", updated)
        patch = git("diff", "--no-ext-diff", "--no-color", "-U0", "--", report)
        print(patch)
        if git("diff", "--numstat", "--", report).strip() != "1\t1\treport.html":
            raise RuntimeError("Expected one removed line and one added line")
        lines = [s[1:] for s in patch.splitlines() if s.startswith(("-<", "+<"))]
        if len(lines) != 2 or target not in lines[0] or lines[0].replace("18 nesting", "21 nesting") != lines[1]:
            raise RuntimeError("Edit changed more than the count")
        await call("validate")
        block = (await call("outline"))["blocks"][2]
        if block["text"] != updated or block["id"] != target:
            raise RuntimeError("Unexpected report contents")

        shot = await call("render", "--out", "check.png")
        if shot["captured"]:
            print("Inspect the layout in", root / "check.png")
        elif require_capture:
            raise RuntimeError("not visually verified")
        else:
            print("not visually verified — open the file and check the layout.")


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--binary", default="opendocs")
    cli.add_argument("--output", type=Path, default=Path("opendocs-demo"))
    cli.add_argument("--no-open", action="store_true")
    cli.add_argument("--require-capture", action="store_true")
    args = cli.parse_args()
    binary = shutil.which(args.binary)
    if not binary or not shutil.which("git"):
        cli.error("Install opendocs and Git first")
    root = args.output.absolute()
    if root.exists():
        cli.error(f"{root} exists. Choose a new --output folder.")
    root.mkdir()
    asyncio.run(build(root, str(Path(binary).resolve()), args.require_capture))
    file = root / "report.html"
    print("Open", file)
    if not args.no_open and not webbrowser.open(file.as_uri()):
        print("No default browser. Open the file manually.")


if __name__ == "__main__":
    main()
