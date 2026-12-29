use image::ImageDecoder as _;
use std::io::Cursor;
use url::Url;

const MAX_IMAGE_DIMENSION: u32 = 16_384;
const MAX_IMAGE_DECODED_BYTES: u64 = 64 * 1024 * 1024;
const SVG_NAMESPACE_URI: &str = "http://www.w3.org/2000/svg";

pub(super) fn resolve_media_type(
    declared_media_type: Option<&str>,
    bytes: &[u8],
) -> Result<&'static str, String> {
    if let Some(declared_media_type) = declared_media_type {
        let media_type = supported_media_type(declared_media_type)
            .ok_or_else(|| format!("unsupported image media type: {declared_media_type}"))?;
        if validate_bytes(media_type, bytes).is_ok() {
            return Ok(media_type);
        }
    }

    let media_type = sniff_media_type(bytes)
        .ok_or_else(|| "subresource is not a supported image".to_string())?;
    validate_bytes(media_type, bytes)?;
    Ok(media_type)
}

pub(super) fn validate_data_url(url: &Url, bytes: &[u8]) -> Result<(), String> {
    let source = &url.as_str()["data:".len()..];
    let (metadata, _) = source.split_once(',').ok_or("data URL has no payload")?;
    let media_type = metadata
        .split_once(';')
        .map_or(metadata, |(media_type, _)| media_type)
        .trim();
    if !media_type.to_ascii_lowercase().starts_with("image/") {
        return Err(format!("data URL media type is not an image: {media_type}"));
    }
    validate_bytes(media_type, bytes)
}

pub(super) fn validate_bytes(media_type: &str, bytes: &[u8]) -> Result<(), String> {
    match media_type.to_ascii_lowercase().as_str() {
        "image/png" => valid_raster(bytes, image::ImageFormat::Png, media_type),
        "image/gif" => valid_raster(bytes, image::ImageFormat::Gif, media_type),
        "image/jpeg" => valid_raster(bytes, image::ImageFormat::Jpeg, media_type),
        "image/webp" => valid_raster(bytes, image::ImageFormat::WebP, media_type),
        "image/svg+xml" => valid_svg(bytes),
        unsupported => Err(format!("unsupported image media type: {unsupported}")),
    }
}

fn valid_raster(bytes: &[u8], format: image::ImageFormat, media_type: &str) -> Result<(), String> {
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_IMAGE_DIMENSION);
    limits.max_image_height = Some(MAX_IMAGE_DIMENSION);
    limits.max_alloc = Some(MAX_IMAGE_DECODED_BYTES);

    let mut reader = image::ImageReader::with_format(Cursor::new(bytes), format);
    reader.limits(limits);
    let decoder = reader
        .into_decoder()
        .map_err(|error| format!("{media_type} payload could not be decoded: {error}"))?;
    let (width, height) = decoder.dimensions();
    let decoded_bytes =
        u64::from(width) * u64::from(height) * u64::from(decoder.color_type().bytes_per_pixel());
    if decoded_bytes > MAX_IMAGE_DECODED_BYTES {
        return Err(format!(
            "{media_type} decoded payload exceeds the {MAX_IMAGE_DECODED_BYTES}-byte limit"
        ));
    }

    image::DynamicImage::from_decoder(decoder)
        .map(|_| ())
        .map_err(|error| format!("{media_type} payload could not be decoded: {error}"))
}

fn supported_media_type(content_type: &str) -> Option<&'static str> {
    let content_type = match content_type.split_once(';') {
        Some((media_type, _)) => media_type,
        None => content_type,
    };
    match content_type.trim().to_ascii_lowercase().as_str() {
        "image/gif" => Some("image/gif"),
        "image/jpeg" => Some("image/jpeg"),
        "image/png" => Some("image/png"),
        "image/svg+xml" => Some("image/svg+xml"),
        "image/webp" => Some("image/webp"),
        _ => None,
    }
}

fn sniff_media_type(bytes: &[u8]) -> Option<&'static str> {
    const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
    const GIF87A_HEADER: &[u8] = b"GIF87a";
    const GIF89A_HEADER: &[u8] = b"GIF89a";
    const JPEG_START_OF_IMAGE: &[u8] = &[0xff, 0xd8];
    const RIFF_SIGNATURE: &[u8] = b"RIFF";
    const WEBP_SIGNATURE: &[u8] = b"WEBP";
    if bytes.starts_with(PNG_SIGNATURE) {
        return Some("image/png");
    }
    if bytes.starts_with(GIF87A_HEADER) || bytes.starts_with(GIF89A_HEADER) {
        return Some("image/gif");
    }
    if bytes.starts_with(JPEG_START_OF_IMAGE) {
        return Some("image/jpeg");
    }
    if is_webp(bytes, RIFF_SIGNATURE, WEBP_SIGNATURE) {
        return Some("image/webp");
    }
    looks_like_svg(bytes).then_some("image/svg+xml")
}

fn looks_like_svg(bytes: &[u8]) -> bool {
    for (index, byte) in bytes.iter().enumerate() {
        if *byte != b'<' {
            continue;
        }
        let name_start = index + 1;
        let name_end = bytes[name_start..]
            .iter()
            .position(|byte| matches!(byte, b' ' | b'\t' | b'\r' | b'\n' | b'/' | b'>' | b'<'))
            .map_or(bytes.len(), |offset| name_start + offset);
        let qualified_name = &bytes[name_start..name_end];
        if qualified_name == b"svg"
            || qualified_name.split(|byte| *byte == b':').next_back() == Some(&b"svg"[..])
        {
            return true;
        }
    }
    false
}

fn is_webp(bytes: &[u8], riff_signature: &[u8], webp_signature: &[u8]) -> bool {
    const WEBP_SIGNATURE_OFFSET: usize = 8;
    const WEBP_SIGNATURE_END: usize = WEBP_SIGNATURE_OFFSET + 4;
    bytes.starts_with(riff_signature)
        && bytes.get(WEBP_SIGNATURE_OFFSET..WEBP_SIGNATURE_END) == Some(webp_signature)
}

fn valid_svg(bytes: &[u8]) -> Result<(), String> {
    let document = xmltree::Element::parse(bytes)
        .map_err(|error| format!("image/svg+xml payload could not be decoded: {error}"))?;
    if document.name == "svg" && document.namespace.as_deref() == Some(SVG_NAMESPACE_URI) {
        Ok(())
    } else {
        Err("image/svg+xml payload root is not an SVG element".to_string())
    }
}

#[cfg(test)]
#[path = "image_data_tests.rs"]
mod tests;
