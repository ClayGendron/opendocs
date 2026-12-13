# MCP for agents

The Model Context Protocol server exposes one tool called `opendocs`. It runs the CLI command tree in the server process. The client receives structured results and can inspect PNG images.

## Connect over stdio

Install the CLI, then configure a local server in your MCP client. Clients that accept an `mcpServers` map can use this example. If the client has a different PATH, use the absolute executable path.

```json
{
  "mcpServers": {
    "opendocs": {
      "command": "opendocs",
      "args": ["mcp"]
    }
  }
}
```

The server works on the local filesystem with your permissions. Use a working directory you control. Resolve relative paths there or pass absolute paths. In a new session, list tools and look for `opendocs`.

## Send commands

Pass the following as the tool arguments. Omit the executable name. Arrays keep spaces and punctuation inside one argument.

```json
{"command":["create","Field notes.html","--type","doc","--title","Estuary field notes"]}
```

Read the JSON text in the first content item. Check `isError` and `success`. Use the heading ID at `data.ids[0]` in the next call. Replace the example ID below.

```json
{"command":["insert","Field notes.html","--after","hg05k6","--tag","p","--text","We counted 21 nesting pairs along the north bank at low tide."]}
```

A string like `"outline report.html"` splits on whitespace. It has no shell quoting or expansion. Stdio belongs to MCP, so document pipes and recursive `mcp` calls return `MCP_TRANSPORT`.

## Try a Python client

With `mcp==1.26.0` installed, save the example alongside [report.html](../report.html) and run it from that directory.

```python
import asyncio
import json
from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client

async def main():
    server = StdioServerParameters(command="opendocs", args=["mcp"])
    async with stdio_client(server) as streams:
        async with ClientSession(*streams) as client:
            await client.initialize()
            reply = await client.call_tool("opendocs", {
                "command": ["outline", "report.html"]
            })
            result = json.loads(reply.content[0].text)
            if reply.isError:
                raise RuntimeError(result["error"])
            print(result["data"]["blocks"])

asyncio.run(main())
```

## Verify delivery

Call `validate` and then `render` on the saved path. Without `--out`, a successful MCP capture returns the PNG as the second content item and leaves no image on disk. Inspect it. If `captured` is false, say **not visually verified**. Read the [verification checklist](verification.md) before handing off the file.

## Presentations and workbooks over MCP

Send the same command arrays for the [deck](slides.md) or [workbook](sheets.md). For example, save the two estuary examples to your working directory. Request a calculated range or a slide image.

```json
{"command":["get","estuary-sheets.html","Summary!A2:B5"]}
```

```json
{"command":["render","estuary-slides.html","--slide","curet4"]}
```

The range response includes both values and raw inputs. The second call returns a PNG of the chart slide as image content. To inspect the original chart at its own resolution, use `images estuary-slides.html kzu6m4`. The client decides how to process the image. See [Working with images](images.md) for file extraction.
