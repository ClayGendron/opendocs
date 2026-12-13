use crate::output::CliError;
use base64::{Engine as _, engine::general_purpose::STANDARD};
pub fn embed(path: &str) -> Result<String, CliError> {
    let bytes = std::fs::read(path).map_err(|e| CliError::new("FILE_READ", e.to_string()))?;
    let mime = identify(&bytes)?;
    Ok(format!("data:{mime};base64,{}", STANDARD.encode(bytes)))
}

// Preserve original bytes. Signature recognition chooses the media type,
// while decoding pixels remains the job of the browser or host.
pub fn identify(bytes: &[u8]) -> Result<&'static str, CliError> {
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
