//! Attach only to a newly launched, installed browser in a private profile.
//! No downloads, user sessions or browser dependencies in the distribution.
use base64::{Engine as _, engine::general_purpose::STANDARD};
use opendocs_core::output::{CliError, Mode, Outcome, Render, Response, Style, Warning};
use serde::Serialize;
use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    net::TcpStream,
    path::Path,
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};
use tungstenite::{Message, WebSocket};

#[derive(Serialize)]
pub struct Shot {
    pub captured: bool,
    pub status: &'static str,
    pub output: Option<String>,
    #[serde(skip)]
    pub png: Option<String>,
}
impl Render for Shot {
    fn render(&self, _: Mode, _: &Style) -> String {
        format!("{}\t{}", self.status, self.output.as_deref().unwrap_or(""))
    }
}

pub fn run(file: &str, out: Option<String>, slide: Option<String>, strict: bool) -> Response<Shot> {
    Response::from((|| {
        let output = out.as_deref().map(Path::new);
        let pdf = output.is_some_and(|p| p.extension().is_some_and(|e| e == "pdf"));
        if !pdf && output.is_some_and(|p| p.extension().and_then(|s| s.to_str()) != Some("png")) {
            return Err(CliError::usage(
                "PNG_PATH",
                "output must end in .png or .pdf",
            ));
        }
        let (doc, _) = super::load(file)?;
        let (source, mut warnings) = opendocs_core::preview::checked(&doc)?;
        if strict && !warnings.is_empty() {
            return Err(CliError::new("WARNINGS", "document has warnings"));
        }
        if let Some(id) = &slide {
            if pdf
                || !doc.deck()
                || !doc
                    .roots
                    .iter()
                    .any(|&i| doc.blocks[i].id.as_ref() == Some(id))
            {
                return Err(CliError::usage(
                    "SLIDE_ID",
                    "select a deck section by id and a PNG destination",
                ));
            }
        }
        let options = CaptureOptions {
            paged: doc.doc_type() == Some(opendocs_core::DocType::Doc),
            pdf,
            deck: doc.deck(),
            slide: slide.as_deref(),
        };
        let result = capture(&source, options);
        let png = match result {
            Ok(png) => png,
            Err(e) => {
                let msg = format!("not visually verified: {e}");
                if strict {
                    return Err(CliError::new("NO_CAPTURE", msg));
                }
                warnings.insert(0, Warning::new("NO_CAPTURE", msg));
                return Ok(Outcome {
                    data: Shot {
                        captured: false,
                        status: "not visually verified",
                        output: None,
                        png: None,
                    },
                    warnings,
                });
            }
        };
        let bytes = STANDARD
            .decode(&png)
            .map_err(|e| CliError::new("CAPTURE", e.to_string()))?;
        if pdf && !bytes.starts_with(b"%PDF-") {
            return Err(CliError::new("CAPTURE", "expected PDF"));
        }
        if !pdf && !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            return Err(CliError::new("CAPTURE", "expected PNG"));
        }

        if let Some(p) = output {
            let err = |e: std::io::Error| CliError::new("FILE_WRITE", e.to_string());
            let mut temp = tempfile::NamedTempFile::new_in(
                p.parent()
                    .filter(|p| !p.as_os_str().is_empty())
                    .unwrap_or(Path::new(".")),
            )
            .map_err(err)?;
            temp.write_all(&bytes).map_err(err)?;
            temp.persist_noclobber(p)
                .map_err(|e| err(e.error))
                .map_err(|e| e.suggest("choose a fresh output path"))?;
        }
        Ok(Outcome {
            warnings,
            data: Shot {
                captured: true,
                status: "captured; inspect before delivery",
                output: out,
                png: (!pdf).then_some(png),
            },
        })
    })())
}
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
struct Browser(Child);
impl Drop for Browser {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
struct Cdp {
    socket: WebSocket<TcpStream>,
    seq: u32,
    session: Option<String>,
}
impl Cdp {
    fn call(&mut self, method: &str, params: Value) -> Result<Value> {
        self.seq += 1;
        let mut request = json!({"id":self.seq,"method":method,"params":params});
        if let Some(id) = &self.session {
            request["sessionId"] = json!(id)
        }
        self.socket
            .send(Message::Text(request.to_string().into()))?;
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(15) {
            let frame = self.socket.read()?;
            if !frame.is_text() {
                continue;
            }
            let mut reply: Value = serde_json::from_str(frame.to_text()?)?;
            if reply["id"] == self.seq {
                if !reply["error"].is_null() {
                    return Err(reply["error"].to_string().into());
                }
                return Ok(reply["result"].take());
            }
        }
        Err("capture timed out".into())
    }
}
fn installed() -> Vec<String> {
    if let Ok(path) = std::env::var("OPENDOCS_BROWSER") {
        return vec![path];
    }
    let mut names = vec![
        "chromium",
        "chromium-browser",
        "google-chrome",
        "google-chrome-stable",
        "msedge",
        "chrome",
    ]
    .into_iter()
    .map(String::from)
    .collect::<Vec<_>>();
    if cfg!(target_os = "macos") {
        for app in ["Google Chrome", "Chromium", "Microsoft Edge"] {
            names.push(format!("/Applications/{app}.app/Contents/MacOS/{app}"))
        }
    }
    if cfg!(windows) {
        for base in ["PROGRAMFILES", "PROGRAMFILES(X86)", "LOCALAPPDATA"]
            .into_iter()
            .filter_map(|k| std::env::var(k).ok())
        {
            for path in [
                "Google/Chrome/Application/chrome.exe",
                "Microsoft/Edge/Application/msedge.exe",
            ] {
                names.push(format!("{base}/{path}"))
            }
        }
    }
    names
}
#[derive(Clone, Copy)]
struct CaptureOptions<'a> {
    paged: bool,
    pdf: bool,
    deck: bool,
    slide: Option<&'a str>,
}
fn capture(html: &str, options: CaptureOptions<'_>) -> Result<String> {
    let mut failure = "no supported system browser".to_owned();
    for program in installed() {
        match capture_in(&program, html, options) {
            Ok(s) => return Ok(s),
            Err(e)
                if e.downcast_ref::<std::io::Error>()
                    .is_some_and(|e| e.kind() == std::io::ErrorKind::NotFound) =>
            {
                continue;
            }
            Err(e) => failure = format!("{program}: {e}"),
        }
    }
    Err(failure.into())
}
fn capture_in(program: &str, html: &str, options: CaptureOptions<'_>) -> Result<String> {
    let profile = tempfile::tempdir()?;
    let mut browser = Browser(
        Command::new(program)
            .args([
                "--headless",
                "--disable-gpu",
                "--no-first-run",
                "--disable-background-networking",
                "--remote-debugging-port=0",
            ])
            .arg(format!("--user-data-dir={}", profile.path().display()))
            .arg("about:blank")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?,
    );
    let start = Instant::now();
    let (port, path) = loop {
        if let Ok(info) = fs::read_to_string(profile.path().join("DevToolsActivePort")) {
            let mut lines = info.lines();
            if let (Some(port), Some(path)) = (lines.next(), lines.next()) {
                break (port.parse::<u16>()?, path.to_owned());
            }
        }
        if start.elapsed() > Duration::from_secs(10) || browser.0.try_wait()?.is_some() {
            return Err("browser did not start".into());
        }
        std::thread::sleep(Duration::from_millis(35));
    };
    let stream = TcpStream::connect(("127.0.0.1", port))?;
    stream.set_read_timeout(Some(Duration::from_secs(15)))?;
    stream.set_write_timeout(Some(Duration::from_secs(15)))?;
    let (socket, _) = tungstenite::client(format!("ws://127.0.0.1:{port}{path}"), stream)?;
    let mut cdp = Cdp {
        socket,
        seq: 0,
        session: None,
    };
    let target = cdp.call("Target.createTarget", json!({"url":"about:blank"}))?;
    let attached = cdp.call(
        "Target.attachToTarget",
        json!({"targetId":target["targetId"],"flatten":true}),
    )?;
    cdp.session = Some(
        attached["sessionId"]
            .as_str()
            .ok_or("missing browser session")?
            .to_owned(),
    );
    cdp.call(
        "Emulation.setDeviceMetricsOverride",
        json!({"width":1100,"height":900,"deviceScaleFactor":1,"mobile":false}),
    )?;
    let frames = cdp.call("Page.getFrameTree", json!({}))?;
    cdp.call(
        "Page.setDocumentContent",
        json!({"frameId":frames["frameTree"]["frame"]["id"],"html":html}),
    )?;
    let ready=cdp.call("Runtime.evaluate",json!({"expression":r#"(async()=>{await document.fonts.ready;await Promise.all([...document.images].map(i=>i.decode()));await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));return document.querySelector('#odoc-content').dataset.paginated||'web'})()"#,"returnByValue":true,"awaitPromise":true}))?;
    if ready["result"]["value"] != if options.paged { "true" } else { "web" } {
        return Err("document layout did not finish".into());
    }
    if options.deck {
        let id = serde_json::to_string(&options.slide)?;
        let script = format!(
            r#"(()=>{{
            const root=document.querySelector('#odoc-content');
            root.classList.add('odoc-export');
            const selection={id};
            for(const slide of root.querySelectorAll('section')){{
                if(selection && slide.dataset.odoc!==selection)slide.remove();
                else if(slide.scrollHeight>slide.clientHeight+2)return false;
            }}
            return !!root.querySelector('section');
        }})()"#
        );
        let result = cdp.call(
            "Runtime.evaluate",
            json!({"expression":script,"returnByValue":true}),
        )?;
        if result["result"]["value"] != true {
            return Err("slide overflows its canvas, split the content before exporting".into());
        }
    }
    if options.pdf {
        let printed=cdp.call("Page.printToPDF",json!({"preferCSSPageSize":true,"printBackground":true,"displayHeaderFooter":false,"marginTop":0,"marginBottom":0,"marginLeft":0,"marginRight":0}))?;
        return Ok(printed["data"].as_str().ok_or("empty PDF")?.to_owned());
    }
    let metrics = cdp.call("Page.getLayoutMetrics", json!({}))?;
    let size = &metrics["cssContentSize"];
    let width = size["width"].as_u64().ok_or("no width")?;
    let height = if options.deck {
        let bounds=cdp.call("Runtime.evaluate",json!({"expression":"Math.ceil(document.querySelector('#odoc-content').getBoundingClientRect().height)","returnByValue":true}))?;
        bounds["result"]["value"].as_u64().ok_or("no deck height")?
    } else {
        size["height"].as_u64().ok_or("no height")?
    };
    if width > 4096 || height > 16000 || width * height > 24_000_000 {
        return Err("page exceeds screenshot limits".into());
    }
    let shot=cdp.call("Page.captureScreenshot",json!({"format":"png","captureBeyondViewport":true,"clip":{"x":0,"y":0,"width":width,"height":height,"scale":1}}))?;
    Ok(shot["data"].as_str().ok_or("no image")?.to_owned())
}
