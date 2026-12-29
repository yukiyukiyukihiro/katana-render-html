use super::*;

#[test]
fn inline_svg_quoted_marker_selector_keeps_triangle_interior_empty() {
    let suffix = MARKER_TEMPLATE.replace("__SELECTOR__", MARKER_SUFFIX_SELECTOR);
    let explicit = MARKER_TEMPLATE.replace("__SELECTOR__", MARKER_ID_SELECTOR);
    with_native_pixels(&explicit, |native| {
        with_native_pixels(&suffix, |suffix| {
            assert!(suffix == native, "native marker selector pixels differ");
        });
        assert_triangle_interior_empty(&native, "native SVG");
        with_inline_pixels(&suffix, |inline_suffix| {
            with_inline_pixels(&explicit, |inline_explicit| {
                assert!(
                    inline_suffix == inline_explicit,
                    "inline marker selector pixels differ"
                );
            });
            with_html_raster_pixels(&suffix, |html_suffix| {
                assert_triangle_interior_empty(&html_suffix, "HTML raster");
                assert!(
                    inline_suffix == html_suffix,
                    "inline/html marker pixels differ"
                );
            });
        });
    });
}

#[test]
fn inline_svg_filled_marker_changes_interior_pixel() {
    let filled = MARKER_TEMPLATE
        .replace("__SELECTOR__", MARKER_SUFFIX_SELECTOR)
        .replace("fill:transparent!important", "fill:#aaa!important");
    with_html_raster_pixels(&filled, |pixels| {
        let interior = pixel_at(&pixels, TRIANGLE_INTERIOR_X, TRIANGLE_INTERIOR_Y);
        assert!(interior.is_some());
        assert_ne!(interior, Some(WHITE.as_slice()));
    });
}

#[test]
fn inline_svg_unused_quoted_css_keeps_shadow_pixels_unchanged() {
    let plain = SHADOW_TEMPLATE.replace("__UNUSED__", "");
    let quoted = SHADOW_TEMPLATE.replace("__UNUSED__", UNUSED_QUOTED_RULE);
    with_native_pixels(&plain, |native| {
        with_native_pixels(&quoted, |quoted| {
            assert!(quoted == native, "native quoted shadow pixels differ");
        });
        let shadow = pixel_at(&native, SHADOW_X, SHADOW_Y);
        assert!(shadow.is_some(), "shadow control pixel missing");
        assert_ne!(shadow, Some(WHITE.as_slice()));
        with_inline_pixels(&plain, |inline_plain| {
            with_inline_pixels(&quoted, |inline_quoted| {
                assert!(
                    inline_plain == inline_quoted,
                    "inline quoted shadow pixels differ"
                );
                with_html_raster_pixels(&quoted, |html_quoted| {
                    let html_shadow = pixel_at(&html_quoted, SHADOW_X, SHADOW_Y);
                    assert!(html_shadow.is_some(), "HTML shadow control pixel missing");
                    assert_ne!(html_shadow, Some(WHITE.as_slice()));
                    assert!(
                        inline_quoted == html_quoted,
                        "inline/html shadow pixels differ"
                    );
                });
            });
        });
    });
}

#[test]
fn inline_svg_multiply_preserves_its_explicit_internal_backdrop() {
    with_native_pixels(MULTIPLY_SVG, |native| {
        assert_eq!(
            pixel_at(&native, MULTIPLY_INTERIOR_X, MULTIPLY_INTERIOR_Y),
            Some(INTERNAL_MULTIPLY_FILL.as_slice())
        );
        with_inline_pixels(MULTIPLY_SVG, |actual| {
            assert_eq!(
                pixel_at(&actual, MULTIPLY_INTERIOR_X, MULTIPLY_INTERIOR_Y),
                Some(INTERNAL_MULTIPLY_FILL.as_slice()),
                "inline SVG must preserve multiplication against its internal background"
            );
        });
    });
}

fn with_native_pixels(svg: &str, action: impl FnOnce(Vec<u8>)) {
    with_raster_pixels(
        SvgRasterizeOps::rasterize_svg(svg, 1.0),
        "native SVG",
        action,
    );
}

fn assert_triangle_interior_empty(pixels: &[u8], route: &str) {
    assert_eq!(
        pixel_at(pixels, TRIANGLE_INTERIOR_X, TRIANGLE_INTERIOR_Y),
        Some(WHITE.as_slice()),
        "{route} triangle interior pixel"
    );
}

fn with_html_raster_pixels(svg: &str, action: impl FnOnce(Vec<u8>)) {
    with_raster_pixels(
        SvgRasterizeOps::rasterize_html_svg(svg, 1.0),
        "HTML SVG raster",
        action,
    );
}

fn with_raster_pixels(
    result: Result<RasterizedSvg, SvgRasterizeError>,
    context: &str,
    action: impl FnOnce(Vec<u8>),
) {
    with_success(result, context, |raster| {
        assert_eq!((raster.width, raster.height), (WIDTH, HEIGHT));
        assert_eq!(
            raster.rgba.len(),
            WIDTH as usize * HEIGHT as usize * RGBA_CHANNELS
        );
        action(raster.rgba);
    });
}

fn with_inline_pixels(svg: &str, action: impl FnOnce(Vec<u8>)) {
    let html = format!(
        "<!doctype html><html><head><style>html,body{{margin:0;width:{WIDTH}px;height:{HEIGHT}px}}</style></head><body>{svg}</body></html>"
    );
    with_inline_html(html, action);
}

pub(super) fn pixel_at(pixels: &[u8], x: usize, y: usize) -> Option<&[u8]> {
    let offset = (y * WIDTH as usize + x) * RGBA_CHANNELS;
    pixels.get(offset..offset + RGBA_CHANNELS)
}
