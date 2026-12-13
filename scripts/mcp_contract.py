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
        await call(["render",d,"--slide",cover,"--out","cover.png"])
        assert png!=Path(root,"cover.png").read_bytes()
        await call(["render",d,"--out","deck.pdf"])
        assert Path(root,"deck.pdf").read_bytes().startswith(b"%PDF")
        def pages(file):
            text=subprocess.check_output(["pdftotext",str(Path(root,file)),"-"]).decode()
            return [" ".join(s.split()) for s in text.split("\f") if s.strip()]
        printed=pages("deck.pdf")
        assert len(printed)==2 and "Closing" in printed[0] and "Talk" in printed[1] and "Thank everyone" not in printed[0],printed
        await call(["render",str(sample),"--out","estuary.pdf"])
        printed=pages("estuary.pdf")
        assert len(printed)==3 and "Sample at the same point" in printed[2] and "Reveal each step" not in printed[2],printed
        await call(["remove",d,page])
        final=(await call(["outline",d]))["data"]["blocks"]
        assert len(final)==1 and final[0]["id"]==cover and final[0]["children"][0]["text"]=="Talk"
        book="budget.html"
        await call(["validate",str(sample.with_name("estuary-sheets.html")),"--fail-on-warning"])
        tab=(await call(["create",book,"--type","sheet","--title","Expenses"]))["data"]["ids"][0]
        await call(["set-range",book,"A1:B3","--values",json.dumps([["item","cost"],["Tea, milk",3],["Bread",5]])])
        await call(["define",book,"Costs","--range","Sheet1!B2:B3"])
        assert (await call(["get",book,"Costs"]))["data"]["values"]==[["3"],["5"]]
        await call(["tab",book,"--name","Report"])
        await call(["set",book,"Report!B1","--formula","=SUM(Costs)+Sheet1!B2"])
        await call(["tab",book,"--rename","Sheet1","--name","June"])
        await call(["set",book,"June!B2","--value","7"])
        report=(await call(["get",book,"Report!B1"]))["data"]
        assert report["values"]==[["19"]] and 'June!B2' in report["inputs"][0][0],report
        assert (await call(["get",book,"June!B2"]))["data"]["id"]==tab
        await call(["export",book,"--tab","June","--out","expenses.csv"])
        csv=Path(root,"expenses.csv").read_bytes()
        assert b'"Tea, milk",7\r\n' in csv
        before=Path(root,book).read_bytes()
        for args in [["export",book,"--tab","Report","--out","expenses.csv"],
                     ["tab",book,"--name","june"],["set",book,"A10001","--value","oops"],
                     ["set-range",book,"A1:B2","--values","[[1]]"],["remove",book,tab]]:
            await call(args,True)
        assert Path(root,book).read_bytes()==before and Path(root,"expenses.csv").read_bytes()==csv
        await call(["drop-tab",book,"Report"])
        await call(["drop-tab",book,"June"],True)
        rows=subprocess.check_output([binary,"get",book,"D1:D10000"],cwd=root)
        assert rows==b"\n"*10000
        values=[["a\tb",'a"b'],["one\ntwo",""]]
        await call(["set-range",book,"D1:E2","--values",json.dumps(values)])
        assert (await call(["get",book,"D1:E2"]))["data"]["values"]==values
        tsv=subprocess.check_output([binary,"get",book,"D1:E2"],cwd=root)
        assert tsv==b'"a\tb"\t"a""b"\n"one\ntwo"\t\n',tsv
        await call(["undefine",book,"costs"])
        await call(["get",book,"Costs"],True)
        literal='</script> & café'
        await call(["set",book,"C1","--value",literal])
        assert (await call(["get",book,"C1"]))["data"]["values"]==[[literal]]
        assert b'\\u003C/script>' in Path(root,book).read_bytes()
        damaged=Path(root,"damaged.html")
        damaged.write_bytes(Path(root,book).read_bytes().replace(b"<td>Bread</td>",b"<td>Rolls</td>"))
        assert (await call(["validate","damaged.html"],True))["data"]["findings"][0]["code"]=="ODOC-R015"
        await call(["set","damaged.html","A1","--value","change"],True)
        print("Workbooks, decks, export and rollback passed")
        print("MCP stdio, native images, disk round trips, CLI parity and recovery passed")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as folder:
        asyncio.run(asyncio.wait_for(main(Path(sys.argv[1]).resolve(), folder), 45))
