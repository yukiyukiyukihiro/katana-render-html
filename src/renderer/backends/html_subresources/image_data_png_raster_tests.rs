const PNG_BIT_DEPTH: u8 = 8;
const PNG_RGBA: u8 = 6;
const IHDR_BYTES: u32 = 13;
const CRC_POLYNOMIAL: u32 = 0xedb8_8320;

use super::*;

fn must_result<T, E>(result: Result<T, E>) -> T {
    assert!(result.is_ok());
    let mut values = result.into_iter().collect::<Vec<_>>();
    values.remove(0)
}

fn must_option<T>(value: Option<T>) -> T {
    assert!(value.is_some());
    let mut values = value.into_iter().collect::<Vec<_>>();
    values.remove(0)
}

#[test]
fn enormous_declared_png_dimensions_are_rejected_before_materialization() {
    let png = png_header_with_dimensions(MAX_IMAGE_DIMENSION + 1, 1);
    assert!(validate_bytes("image/png", &png).is_err());

    let oversized_image = image::DynamicImage::new_luma8(8_193, 8_192);
    let mut encoded_png = std::io::Cursor::new(Vec::new());
    must_result(oversized_image.write_to(&mut encoded_png, image::ImageFormat::Png));
    let error = must_option(validate_bytes("image/png", encoded_png.get_ref()).err());
    assert!(
        error.contains("decoded payload exceeds the 67108864-byte limit"),
        "{error}"
    );
}

#[test]
fn unsupported_payloads_and_data_url_shapes_are_rejected() {
    assert!(resolve_media_type(None, b"not an image").is_err());
    assert!(validate_bytes("image/png", &png_header_with_dimensions(1, 1)).is_err());
    assert_eq!(
        validate_data_url(&must_result(Url::parse("data:image/png")), b""),
        Err("data URL has no payload".to_string())
    );
    assert_eq!(
        validate_bytes("image/bmp", b""),
        Err("unsupported image media type: image/bmp".to_string())
    );
}

#[test]
fn supported_raster_payloads_and_image_data_urls_are_validated() {
    for (format, media_type) in [
        (image::ImageFormat::Gif, "image/gif"),
        (image::ImageFormat::Jpeg, "image/jpeg"),
        (image::ImageFormat::Png, "image/png"),
        (image::ImageFormat::WebP, "image/webp"),
    ] {
        assert_valid_raster_media_type(format, media_type);
    }

    assert_eq!(
        validate_data_url(&must_result(Url::parse("data:text/plain,payload")), b"text"),
        Err("data URL media type is not an image: text/plain".to_string())
    );
    assert!(
        validate_data_url(
            &must_result(Url::parse("data:image/png,payload")),
            b"invalid"
        )
        .is_err()
    );
}

#[test]
fn corrupt_raster_payload_reports_decode_failure_after_header_validation() {
    let image = image::DynamicImage::new_rgb8(1, 1);
    let mut encoded = std::io::Cursor::new(Vec::new());
    must_result(image.write_to(&mut encoded, image::ImageFormat::Png));
    let mut corrupt = encoded.into_inner();
    let data_chunk = must_option(corrupt.windows(4).position(|field| field == b"IDAT"));
    corrupt[data_chunk + 4] = 0;
    assert!(
        image::ImageReader::with_format(std::io::Cursor::new(&corrupt), image::ImageFormat::Png,)
            .into_decoder()
            .is_ok()
    );

    let error = must_option(validate_bytes("image/png", &corrupt).err());
    assert!(error.contains("image/png payload could not be decoded"));
}

fn assert_valid_raster_media_type(format: image::ImageFormat, media_type: &str) {
    let image = image::DynamicImage::new_rgb8(1, 1);
    let mut bytes = std::io::Cursor::new(Vec::new());
    must_result(image.write_to(&mut bytes, format));
    let bytes = bytes.into_inner();
    assert_eq!(resolve_media_type(None, &bytes), Ok(media_type));
    assert_eq!(resolve_media_type(Some(media_type), &bytes), Ok(media_type));
    assert_eq!(
        validate_data_url(
            &must_result(Url::parse(&format!(
                "data:{media_type};charset=binary,payload"
            ))),
            &bytes
        ),
        Ok(())
    );
}

#[test]
fn invalid_declared_media_type_falls_back_to_a_fully_validated_sniffed_type() {
    const GIF: &[u8] =
        b"GIF89a\x01\0\x01\0\x80\0\0\0\0\0\xff\xff\xff,\0\0\0\0\x01\0\x01\0\0\x02\x01L\0;";

    assert_eq!(resolve_media_type(Some("image/png"), GIF), Ok("image/gif"));
    assert!(resolve_media_type(Some("image/gif"), b"GIF89a").is_err());
    let oversized_png = png_header_with_dimensions(MAX_IMAGE_DIMENSION + 1, 1);
    assert!(resolve_media_type(Some("image/gif"), &oversized_png).is_err());
}

fn png_header_with_dimensions(width: u32, height: u32) -> Vec<u8> {
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut header = b"IHDR".to_vec();
    header.extend_from_slice(&width.to_be_bytes());
    header.extend_from_slice(&height.to_be_bytes());
    header.extend_from_slice(&[PNG_BIT_DEPTH, PNG_RGBA, 0, 0, 0]);
    png.extend_from_slice(&(IHDR_BYTES).to_be_bytes());
    png.extend_from_slice(&header);
    png.extend_from_slice(&png_crc32(&header).to_be_bytes());
    png
}

fn png_crc32(bytes: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..u8::BITS {
            crc = (crc >> 1) ^ (CRC_POLYNOMIAL & (0_u32.wrapping_sub(crc & 1)));
        }
    }
    !crc
}
