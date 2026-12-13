"""Run from repo root with a built opendocs binary, npm ci and python-docx 1.2.0."""
from base64 import b64encode
from io import BytesIO
import json
import os
from pathlib import Path
import random
import struct
import subprocess
import sys
import tempfile
import zlib

from docx import Document
from docx.oxml.ns import qn

ROOT = Path(__file__).resolve().parents[1]
BIN = Path(sys.argv[1]).resolve()
TITLE = "River monitoring and the annual field survey"
REVISED = "Surveyors will visit each crossing in September and compare the two sets of water readings before the winter rains."
EXTRA = "The local library will keep a printed copy of the map and a binder of field observations at the front desk."
PARA_ID = qn("w14:paraId")


def cli(*args):
    return subprocess.check_output([BIN, *args], text=True)


def png():
    rng = random.Random(8)
    def chunk(tag, payload):
        return struct.pack(">I", len(payload)) + tag + payload + struct.pack(">I", zlib.crc32(tag + payload))
    raw = b"".join(b"\0" + rng.randbytes(128*3) for _ in range(128))
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB",128,128,8,2,0,0,0))
            + chunk(b"IDAT", zlib.compress(raw)) + chunk(b"IEND", b""))


def word_id(n):
    return f"{n * 2654435761 % (2**31):08X}"


def setup(count, illustrated):
    paragraphs = [f"Station {i+1}. The survey team inspected the riverbank after the spring flood. "
                  f"They recorded {i%17+1} damaged markers, photographed each access path and sent the map to the county office."
                  for i in range(count)]
    doc = Document()
    doc.add_heading(TITLE, 0)._p.set(PARA_ID, word_id(1))
    for i,text in enumerate(paragraphs):
        doc.add_paragraph(text)._p.set(PARA_ID, word_id(i+2))
    if illustrated:
        doc.add_picture(BytesIO(png()))
        doc.paragraphs[-1]._p.set(PARA_ID, word_id(count+2))
    doc.save("sample.docx")
    # Build fixtures outside the measured loop. The writer supplies all ids.
    for kind in ["web","doc"]:
        name = kind+".html"
        head = cli("create",name,"--type",kind,"--title",TITLE).strip()
        ops = [dict(op="insert",after=head,tag="p",text=t) for t in reversed(paragraphs)]
        if illustrated:
            ops.insert(0,dict(op="insert",after=head,tag="hr",text=""))
        cli("batch",name,"--ops",json.dumps(ops,separators=(",",":")))
        if illustrated:
            # v0.1 has no image insert verb. Only the benchmark generator
            # substitutes the last rule for a valid image with the same id.
            p=Path(name)
            p.write_text(p.read_text().replace('<hr data-odoc=', '<img src="data:image/png;base64,'+
                         b64encode(png()).decode()+'" alt="Noise sample" data-odoc='))
        cli("validate",name,"--fail-on-warning")
    Path("doc.html").rename("sample.html")
    return [TITLE]+paragraphs+([""] if illustrated else [])


def docx_tool(verb, file, *args):
    """Comparable local adapter over Word's persisted paragraph ids."""
    d = Document(file)
    blocks={p._p.get(PARA_ID):p for p in d.paragraphs}
    if verb=="outline":
        items=[]
        for i,(key,p) in enumerate(blocks.items()):
            item=dict(id=key, tag="h1" if i==0 else "p" if p.text else "img",depth=0)
            if p.text:
                item["text"]=p.text
            items.append(item)
        data=dict(file=file,type="docx",title=TITLE,blocks=items)
    else:
        key=args[1] if verb=="insert" else args[0]
        p=blocks[key]
        if verb=="edit":
            p.text=args[2]
        elif verb=="insert":
            new=d.add_paragraph(args[3])
            key=word_id(999)
            new._p.set(PARA_ID,key)
            p._p.addnext(new._p)
        elif verb=="move":
            blocks[args[2]]._p.addprevious(p._p)
        elif verb=="remove":
            p._p.getparent().remove(p._p)
        else:
            raise ValueError(verb)
        d.save(file)
        data=dict(ids=[key])
    return dict(success=True,data=data,warnings=[])


def measure(name, expected):
    transcript=[]
    failures=0
    def call(verb,*args):
        nonlocal failures
        request=[verb,name,*args]
        try:
            if name.endswith('docx'):
                result=docx_tool(*request)
            else:
                # A nonzero process exit still carries the tool's JSON response.
                completed=subprocess.run([BIN,"--json",*request],capture_output=True,text=True)
                result=json.loads(completed.stdout)
                if result["success"] != (completed.returncode==0):
                    raise RuntimeError("process and response disagree")
        except Exception as ex:
            result={"success":False,"error":str(ex)}
        transcript.append((request,result))
        if not result['success']:
            failures+=1
            raise RuntimeError(result)
        return result["data"]
    try:
        blocks=call("outline")["blocks"]
        a,b,c=(x["id"] for x in blocks[1:4])
        call("edit",a,"--text",REVISED)
        new=call("insert","--after",a,"--text",EXTRA)["ids"][0]
        call("move",new,"--before",a)
        call("remove",c)
        final=call("outline")["blocks"]
        assert [p.get("text","") for p in final]==[TITLE,EXTRA,REVISED,expected[2],*expected[4:]]
        original=[p["id"] for p in blocks]
        assert [p["id"] for p in final]==[original[0],new,a,b,*original[4:]]
    except (AssertionError,KeyError,RuntimeError):
        failures=max(1,failures)
    return transcript,failures


def main():
    for label,n,image in [('letter',4,False),('report',24,False),('manual',160,False),('illustrated',5,True)]:
        with tempfile.TemporaryDirectory() as folder:
            os.chdir(folder)
            expected=setup(n,image)
            summary={"case":label,"paragraphs":n,"bytes":{f:Path(f).stat().st_size for f in ["web.html","sample.html","sample.docx"]}}
            texts=[Path("sample.html").read_text(),cli("read","sample.html")]
            for name in ("sample.html","sample.docx"):
                trace,errors=measure(name,expected)
                summary[name]={"calls":len(trace),"failures":errors}
                texts.extend(json.dumps(t,ensure_ascii=False,separators=(",",":")) for step in trace for t in step)
            costs=json.loads(subprocess.check_output(["node",str(ROOT/"benchmarks/count.mjs")],input=json.dumps(texts),text=True))
            summary["full_html_tokens"],summary["markdown_tokens"]=costs[:2]
            cursor=2
            for name in ("sample.html","sample.docx"):
                end=cursor+2*summary[name]["calls"]
                summary[name]["request_tokens"]=sum(costs[cursor:end:2])
                summary[name]["result_tokens"]=sum(costs[cursor+1:end:2])
                summary[name]["total"]=sum(costs[cursor:end])
                cursor=end
            print(json.dumps(summary),flush=True)
            os.chdir(ROOT)


if __name__=="__main__":
    main()
