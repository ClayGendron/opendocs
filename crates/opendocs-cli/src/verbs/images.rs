//! Hand an original embedded image to the host without text-tokenizing its URI.
use base64::{Engine as _, engine::general_purpose::STANDARD};
use opendocs_core::output::{CliError, Mode, Outcome, Render, Response, Style};
use serde::Serialize;
use std::{io::Write, path::Path};

#[derive(Serialize)]
pub struct Images {
    pub images: Vec<Info>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
    #[serde(skip)]
    pub content: Option<(String, String)>,
}
#[derive(Serialize)]
pub struct Info {
    id: String,
    alt: String,
    mime: String,
    bytes: usize,
}
impl Render for Images {
    fn render(&self, _: Mode, _: &Style) -> String {
        self.images
            .iter()
            .map(|i| {
                format!(
                    "{}\t{}\t{}\t{}",
                    i.id,
                    i.mime,
                    i.bytes,
                    i.alt.replace(['\n', '\t', '\r'], " ")
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

pub fn embed(path: &str) -> Result<String, CliError> {
    let bytes = std::fs::read(path).map_err(|e| CliError::new("FILE_READ", e.to_string()))?;
    let mime = identify(&bytes)?;
    Ok(format!("data:{mime};base64,{}", STANDARD.encode(bytes)))
}

// Preserve original bytes. Signature recognition chooses the media type,
// while decoding pixels remains the job of the browser or host.
fn identify(bytes: &[u8]) -> Result<&'static str, CliError> {
    let kind = match bytes {
        [137, 80, 78, 71, 13, 10, 26, 10, ..] => "image/png",
        [0xff, 0xd8, 0xff, ..] => "image/jpeg",
        [b'G', b'I', b'F', b'8', b'7' | b'9', b'a', ..] => "image/gif",
        [b'B', b'M', ..] if bytes.len() >= 26 => "image/bmp",
        _ if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") => "image/webp",
        _ if matches!(bytes.get(4..12), Some(b"ftypavif" | b"ftypavis")) => "image/avif",
        _ if std::str::from_utf8(bytes).is_ok_and(|s| {
            let s = s.trim_start_matches('\u{feff}').trim_start();
            (s.starts_with("<svg")
                || s.starts_with("<?xml")
                || s.starts_with("<!--")
                || s.starts_with("<!DOCTYPE svg"))
                && s.contains("<svg")
                && (s.contains("</svg>") || s.ends_with("/>"))
        }) =>
        {
            "image/svg+xml"
        }
        _ => {
            return Err(CliError::new(
                "IMAGE_TYPE",
                "expected a PNG, JPEG, GIF, WebP, AVIF, BMP or SVG image",
            ));
        }
    };
    Ok(kind)
}

fn save(path: &Path, mime: &str, bytes: &[u8]) -> Result<(), CliError> {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let expected = match mime {
        "image/jpeg" if ext == "jpg" => "jpg",
        "image/svg+xml" => "svg",
        _ => mime.trim_start_matches("image/"),
    };
    if expected != ext {
        return Err(CliError::usage(
            "IMAGE_PATH",
            format!("use a fresh .{expected} filename"),
        ));
    }
    let error = |e: std::io::Error| CliError::new("FILE_WRITE", e.to_string());
    let mut tmp = tempfile::NamedTempFile::new_in(
        path.parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new(".")),
    )
    .map_err(error)?;
    tmp.write_all(bytes).map_err(error)?;
    tmp.as_file().sync_all().map_err(error)?;
    tmp.persist_noclobber(path).map_err(|e| error(e.error))?;
    Ok(())
}
pub fn run(
    file: &str,
    id: Option<String>,
    out: Option<String>,
    mcp: bool,
    strict: bool,
) -> Response<Images> {
    Response::from((|| {
        if id
            .as_ref()
            .is_some_and(|v| !opendocs_core::validate::is_valid_id(v))
        {
            return Err(CliError::usage(
                "INVALID_ID",
                "choose an image id from images FILE",
            ));
        }
        if id.is_none() && out.is_some() || !mcp && id.is_some() && out.is_none() {
            return Err(CliError::usage(
                "IMAGE_PATH",
                "list with images FILE, extract with images FILE ID --out PATH",
            ));
        }
        let (doc, _) = super::load(file)?;
        let warnings = opendocs_core::mutation::check(&doc)?;
        if strict && !warnings.is_empty() {
            return Err(CliError::new("WARNINGS", "document has warnings"));
        }
        let mut data = Images {
            images: vec![],
            output: out,
            content: None,
        };
        for block in doc
            .blocks
            .iter()
            .filter(|b| b.tag == "img" && (id.is_none() || id == b.id))
        {
            let tag = &doc.tokens[block.token];
            let attr = |key: &str| tag.attr(key).map(|a| a.value.as_str()).unwrap_or("");
            let invalid = || CliError::new("IMAGE_DATA", "expected an embedded image data URI");
            let url = data_url::DataUrl::process(attr("src")).map_err(|_| invalid())?;
            let (bytes, _) = url.decode_to_vec().map_err(|_| invalid())?;
            let mime = identify(&bytes)?;
            let declared = url.mime_type();
            if declared.type_ != "image" || declared.subtype != mime.trim_start_matches("image/") {
                return Err(CliError::new(
                    "IMAGE_TYPE",
                    "embedded MIME type and image signature disagree",
                ));
            }
            if let Some(path) = &data.output {
                save(Path::new(path), mime, &bytes)?;
            } else if id.is_some() && mcp {
                data.content = Some((STANDARD.encode(&bytes), mime.into()));
            }
            data.images.push(Info {
                id: attr("data-odoc").into(),
                alt: attr("alt").into(),
                mime: mime.into(),
                bytes: bytes.len(),
            });
        }
        if id.is_some() && data.images.is_empty() {
            return Err(CliError::new(
                "IMAGE_NOT_FOUND",
                "choose an image id from images FILE",
            ));
        }
        Ok(Outcome { data, warnings })
    })())
}
