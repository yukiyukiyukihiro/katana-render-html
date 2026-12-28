use super::{HtmlBrowserViewport, maximum_document_scroll};

#[test]
fn fractional_document_end_matches_chrome_scroll_height() {
    let viewport = HtmlBrowserViewport {
        width: 320,
        height: 240,
        device_scale_factor: 1.0,
    };
    for (height, expected) in [
        (300.125, 60.0),
        (300.484_38, 60.0),
        (300.5, 61.0),
        (300.75, 61.0),
        (300.984_38, 61.0),
        (200.0, 0.0),
    ] {
        assert_eq!(maximum_document_scroll(height, viewport), expected);
    }
}
