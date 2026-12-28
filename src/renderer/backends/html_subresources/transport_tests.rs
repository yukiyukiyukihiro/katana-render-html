use super::data_url::MAX_PERCENT_ENCODED_DATA_URL_BYTES;
use super::{
    MAX_BASE64_DATA_URL_BYTES, MAX_PERCENT_ENCODED_BASE64_DATA_URL_BYTES, MAX_SUBRESOURCE_BYTES,
    check_data_url_size, decode_data_url, decode_forgiving_base64, load_image_data_url, load_text,
    normalize_forgiving_base64,
};
use base64::Engine as _;
use url::Url;

#[test]
fn image_data_urls_require_a_decodable_image_payload() {
    with_url(
        "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=",
        |image| {
            assert_eq!(
                load_image_data_url(image).ok().as_deref(),
                Some(image.as_str())
            );
        },
    );
    with_url("data:image/png;base64,!", |url| {
        assert!(load_image_data_url(url).is_err());
    });
    with_url("data:image/png;base64,AAAA", |url| {
        assert!(load_image_data_url(url).is_err());
    });
    with_url("data:image/jpeg;base64,/9j/2Q==", |url| {
        assert!(load_image_data_url(url).is_err());
    });
    with_url("data:text/plain;base64,aGVsbG8=", |url| {
        assert!(load_image_data_url(url).is_err());
    });
}

#[test]
fn base64_padding_is_supplemented_only_when_the_payload_is_unpadded() {
    assert_eq!(decode_forgiving_base64(b"AA"), Ok(vec![0]));
    assert_eq!(decode_forgiving_base64(b"AAA"), Ok(vec![0, 0]));
    assert_eq!(decode_forgiving_base64(b"AA=="), Ok(vec![0]));
    assert!(decode_forgiving_base64(b"AA=").is_err());
    assert!(decode_forgiving_base64(b"AAAA=").is_err());
}

#[test]
fn forgiving_base64_size_is_measured_after_ascii_whitespace_is_removed() {
    let payload = b" A\tA\nA\r";
    assert_eq!(normalize_forgiving_base64(payload), b"AAA");
    assert_eq!(decode_forgiving_base64(payload), Ok(vec![0, 0]));
}

#[test]
fn percent_decoded_ascii_whitespace_is_ignored_in_base64_payloads() {
    let encoded = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
    let source = format!(
        "data:image/png;base64,{}%20{}%09{}%0A{}%0C{}%0D{}",
        &encoded[..8],
        &encoded[8..16],
        &encoded[16..24],
        &encoded[24..32],
        &encoded[32..40],
        &encoded[40..],
    );
    with_url(&source, |url| {
        assert_eq!(
            load_image_data_url(url).ok().as_deref(),
            Some(source.as_str())
        );
    });
}

#[test]
fn percent_decoded_base64_payloads_are_limited_before_base64_decoding() {
    let oversized_payload = "A".repeat(MAX_BASE64_DATA_URL_BYTES as usize + 1);
    let source = format!("data:text/plain;base64,{oversized_payload}");
    with_url(&source, |url| {
        assert!(matches!(
            decode_data_url(url),
            Err(error) if error.contains("base64 encoded payload exceeds")
        ));
    });
}

#[test]
fn percent_encoded_payloads_are_limited_after_decoding() {
    let payload = "%41".repeat(MAX_SUBRESOURCE_BYTES as usize);
    let source = format!("data:text/plain,{payload}");
    with_url(&source, |url| {
        assert_eq!(
            decode_data_url(url).ok().as_deref().map(<[u8]>::len),
            Some(MAX_SUBRESOURCE_BYTES as usize)
        );
    });
}

#[test]
fn decoded_data_url_size_uses_the_subresource_limit() {
    assert!(matches!(
        check_data_url_size(MAX_SUBRESOURCE_BYTES as usize + 1, MAX_SUBRESOURCE_BYTES, "decoded"),
        Err(error) if error.contains("decoded payload exceeds")
    ));
    assert!(
        check_data_url_size(
            MAX_SUBRESOURCE_BYTES as usize,
            MAX_SUBRESOURCE_BYTES,
            "decoded"
        )
        .is_ok()
    );
}

#[test]
fn encoded_data_url_size_allows_base64_expansion_at_the_decoded_limit() {
    assert!(
        check_data_url_size(
            MAX_BASE64_DATA_URL_BYTES as usize,
            MAX_BASE64_DATA_URL_BYTES,
            "encoded"
        )
        .is_ok()
    );
    assert!(matches!(
        check_data_url_size(
            MAX_BASE64_DATA_URL_BYTES as usize + 1,
            MAX_BASE64_DATA_URL_BYTES,
            "encoded"
        ),
        Err(error) if error.contains("encoded payload exceeds")
    ));
}

#[path = "transport_data_url_tests.rs"]
mod data_url;
use data_url::with_url;
