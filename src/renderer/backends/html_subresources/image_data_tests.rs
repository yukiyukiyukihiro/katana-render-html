use super::{
    MAX_IMAGE_DIMENSION, resolve_media_type, supported_media_type, validate_bytes,
    validate_data_url,
};
use url::Url;

#[test]
fn declared_content_types_are_limited_to_supported_images() {
    assert_eq!(supported_media_type("image/gif"), Some("image/gif"));
    assert_eq!(
        supported_media_type("image/jpeg; charset=binary"),
        Some("image/jpeg")
    );
    assert_eq!(
        supported_media_type(" image/png ; charset=binary"),
        Some("image/png")
    );
    assert_eq!(supported_media_type("image/svg+xml"), Some("image/svg+xml"));
    assert_eq!(supported_media_type("image/webp"), Some("image/webp"));
    assert!(resolve_media_type(Some("text/plain"), b"").is_err());
}

#[test]
fn sniffed_signatures_are_decoded_before_the_media_type_is_accepted() {
    const GIF: &[u8] =
        b"GIF89a\x01\0\x01\0\x80\0\0\0\0\0\xff\xff\xff,\0\0\0\0\x01\0\x01\0\0\x02\x01L\0;";

    assert_eq!(resolve_media_type(None, GIF), Ok("image/gif"));
    assert!(resolve_media_type(None, b"\x89PNG\r\n\x1a\n").is_err());
    assert!(resolve_media_type(None, &[0xff, 0xd8]).is_err());
    assert!(resolve_media_type(None, b"RIFF\0\0\0\0WEBP").is_err());
}

#[test]
fn unsupported_declared_type_is_rejected_even_when_bytes_sniff_as_an_image() {
    const GIF: &[u8] =
        b"GIF89a\x01\0\x01\0\x80\0\0\0\0\0\xff\xff\xff,\0\0\0\0\x01\0\x01\0\0\x02\x01L\0;";

    assert!(resolve_media_type(Some("text/plain"), GIF).is_err());
}

#[test]
fn svg_root_name_is_case_sensitive() {
    assert!(
        validate_bytes(
            "image/svg+xml",
            br#"<svg xmlns="http://www.w3.org/2000/svg"/>"#
        )
        .is_ok()
    );
    assert!(
        validate_bytes(
            "image/svg+xml",
            br#"<SVG xmlns="http://www.w3.org/2000/svg"/>"#
        )
        .is_err()
    );
}

#[test]
fn svg_root_must_use_the_svg_namespace() {
    assert!(validate_bytes("image/svg+xml", br#"<x:svg xmlns:x="urn:not-svg"/>"#).is_err());
    assert!(validate_bytes("image/svg+xml", b"<svg").is_err());
    assert_eq!(
        resolve_media_type(None, br#"<svg xmlns="http://www.w3.org/2000/svg"/>"#),
        Ok("image/svg+xml")
    );
}

#[test]
fn sniffed_svg_with_declaration_is_validated_after_candidate_scan() {
    assert_eq!(
        resolve_media_type(
            None,
            br#"<?xml version="1.0"?><svg xmlns="http://www.w3.org/2000/svg"/>"#
        ),
        Ok("image/svg+xml")
    );
}

#[test]
fn sniffed_namespace_prefixed_svg_root_is_fully_validated() {
    assert_eq!(
        resolve_media_type(
            None,
            br#"<?xml version="1.0"?><x:svg xmlns:x="http://www.w3.org/2000/svg"/>"#
        ),
        Ok("image/svg+xml")
    );
    assert!(resolve_media_type(None, br#"<x:svg xmlns:x="urn:not-svg"/>"#).is_err());
}

#[test]
fn svg_sniffing_many_less_than_bytes_does_not_rescan_the_payload() {
    let payload = b"<".repeat(100_000);

    assert!(resolve_media_type(None, &payload).is_err());
}

#[path = "image_data_png_raster_tests.rs"]
mod png_raster;
