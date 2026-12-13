"""Drive the built binary through the official Python MCP client over stdio."""
import asyncio
import base64
import json
from pathlib import Path
import subprocess
import sys
import tempfile

from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client


async def main(binary, root):
    params = StdioServerParameters(command=str(binary), args=["mcp"], cwd=root)
    async with stdio_client(params) as (reader, writer), ClientSession(reader, writer) as session:
        await session.initialize()
        tools = (await session.list_tools()).tools
        assert [t.name for t in tools] == ["opendocs"]
        assert set(tools[0].inputSchema["properties"]) == {"command"}
        assert "inspect" in tools[0].description

        async def call(command, error=False):
            reply = await session.call_tool("opendocs", {"command": command})
            assert bool(reply.isError) == error, reply
            value = json.loads(reply.content[0].text)
            assert value["success"] != error
            return value

        name = "test file.html"
        created = await call(["create", name, "--title", "MCP test"])
        assert created["warnings"][0]["code"] == "BUDGET"
        heading = created["data"]["ids"][0]
        text = "Literal $HOME & words with spaces"
        await call(["edit", name, heading, "--text", text])
        for cmd in [["outline", name], ["read", name], ["validate", name]]:
            cli = subprocess.check_output([binary, "--json", *cmd], cwd=root)
            assert await call(cmd) == json.loads(cli)
        assert text in (await call(["outline", name]))["data"]["blocks"][0]["text"]
        for bad, code in [("read -","MCP_TRANSPORT"), ("mcp","MCP_TRANSPORT"),
                          ("unknown","USAGE"), (["remove",name,"*"],"INVALID_ID")]:
            assert (await call(bad, True))["error"]["code"] == code
        await call("create sample.html --title sample")
        await call("validate sample.html")
        image = await session.call_tool("opendocs", {"command": ["render", name]})
        assert not image.isError, image
        assert json.loads(image.content[0].text)["data"]["captured"], image.content[0]
        assert image.content[1].mimeType == "image/png"
        assert base64.b64decode(image.content[1].data).startswith(b"\x89PNG\r\n\x1a\n")
        print("MCP stdio, CLI parity and recovery passed")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as folder:
        asyncio.run(asyncio.wait_for(main(Path(sys.argv[1]).resolve(), folder), 45))
