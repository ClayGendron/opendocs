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

        help_result = await session.call_tool("opendocs", {"command":[]})
        assert not help_result.isError and "Usage" in help_result.content[0].text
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
                          (["edit","-",heading,"--text","x","-o","out.html"],"MCP_TRANSPORT"),
                          (["edit",name,heading,"--text","x","-o","-"],"MCP_TRANSPORT"),
                          ("unknown","USAGE"), (["remove",name,"*"],"INVALID_ID")]:
            assert (await call(bad, True))["error"]["code"] == code
        await call("create sample.html --title sample")
        await call("validate sample.html")
        image = await session.call_tool("opendocs", {"command": ["render", name]})
        assert not image.isError, image
        assert json.loads(image.content[0].text)["data"]["captured"], image.content[0]
        assert image.content[1].mimeType == "image/png"
        assert base64.b64decode(image.content[1].data).startswith(b"\x89PNG\r\n\x1a\n")
        new = await call("create empty.html --type doc --title Empty")
        await call(["remove","empty.html",new["data"]["ids"][0]])
        first = await call("render empty.html --out sample.png")
        assert first["data"]["captured"]
        saved = Path(root, "sample.png").read_bytes()
        assert (await call("render empty.html --out sample.png",True))["error"]["code"]=="FILE_WRITE"
        assert Path(root, "sample.png").read_bytes()==saved
        article = Path(__file__).resolve().parents[1] / "spec/fixtures/web-article.html"
        picture = Path(__file__).resolve().parents[1] / "desktop/src-tauri/icons/128x128.png"
        listed = await call(["images",str(article)])
        chart = listed["data"]["images"][0]
        assert chart["mime"]=="image/svg+xml" and chart["bytes"]>100
        compact = await call(["read",str(article),"--image-refs"])
        assert "odoc-image:"+chart["id"] in compact["data"] and "data:image" not in compact["data"]
        saved_image = await call(["images",str(article),chart["id"],"--out","chart.svg"])
        assert b"<svg" in Path(root,"chart.svg").read_bytes()
        assert saved_image["data"]["images"] == [chart]
        anchor = (await call(["outline",name]))["data"]["blocks"][0]["id"]
        alt='Figure "1" & chart'
        added=await call(["insert",name,"--after",anchor,"--image",str(picture),"--alt",alt])
        block=added["data"]["ids"][0]
        native=await session.call_tool("opendocs",{"command":["images",name,block]})
        assert not native.isError and len(native.content)==2
        assert "base64" not in native.content[0].text
        assert native.content[1].mimeType=="image/png"
        assert base64.b64decode(native.content[1].data)==picture.read_bytes()
        assert json.loads(native.content[0].text)["data"]["images"][0]["alt"]==alt
        await call(["images",name,block,"--out","chart.svg"],True)
        await call(["images",name,block,"--out","original.png"])
        await call(["images",name,block,"--out","original.png"],True)
        assert Path(root,"original.png").read_bytes()==picture.read_bytes()
        modified=await call(["edit",name,block,"--image","chart.svg","--alt","Chart"])
        assert modified["data"]["ids"]==[block]
        raw=subprocess.check_output([binary,"images",name,block,"--out","export.svg"],cwd=root)
        assert block.encode() in raw
        assert Path(root,"export.svg").read_bytes()==Path(root,"chart.svg").read_bytes()
        before=Path(root,name).read_bytes()
        await call(["edit",name,anchor,"--image","chart.svg","--alt","Oops"],True)
        await call(["insert",name,"--after",anchor,"--image",name,"--alt","Oops"],True)
        assert before==Path(root,name).read_bytes()
        sample = article.parents[1]/"examples/estuary-slides.html"
        await call(["validate",str(sample),"--fail-on-warning"])
        d="deck.html"
        cover=(await call(["create",d,"--title","Talk","--type","slide","--aspect","4:3"]))["data"]["ids"][0]
        one=Path(root,d).read_bytes()
        await call(["remove",d,cover],True)
        assert Path(root,d).read_bytes()==one
        page=(await call(["insert",d,"--tag","section","--text","Q&A","--after",cover]))["data"]["ids"][0]
        h=(await call(["outline",d]))["data"]["blocks"][1]["children"][0]["id"]
        await call(["edit",d,h,"--text","Closing"])
        note=(await call(["insert",d,"--tag","aside","--after",h,"--text","Thank everyone"]))["data"]["ids"][0]
        await call(["insert",d,"--tag","aside","--after",h,"--text","Duplicate"], True)
        await call(["move",d,page,"--before",cover])
        assert (await call(["outline",d]))["data"]["blocks"][0]["children"][1]["id"]==note
        await call(["render",d,"--slide",page,"--out","slide.png"])
        png=Path(root,"slide.png").read_bytes()
        assert abs(int.from_bytes(png[16:20],"big")*.75-int.from_bytes(png[20:24],"big"))<=1
        await call(["render",d,"--out","deck.pdf"])
        assert Path(root,"deck.pdf").read_bytes().startswith(b"%PDF")
        await call(["remove",d,page])
        final=(await call(["outline",d]))["data"]["blocks"]
        assert len(final)==1 and final[0]["id"]==cover and final[0]["children"][0]["text"]=="Talk"
        print("MCP stdio, native images, disk round trips, CLI parity and recovery passed")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as folder:
        asyncio.run(asyncio.wait_for(main(Path(sys.argv[1]).resolve(), folder), 45))
