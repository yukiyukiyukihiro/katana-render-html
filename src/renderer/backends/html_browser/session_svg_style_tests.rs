use crate::markdown::svg_rasterize::{RasterizedSvg, SvgRasterizeError, SvgRasterizeOps};
use crate::{HtmlBrowserSession, HtmlBrowserSource, HtmlBrowserViewport, HtmlRuntime};

const WIDTH: u32 = 100;
const HEIGHT: u32 = 80;
const RGBA_CHANNELS: usize = 4;
/* WHY: ストロークのアンチエイリアス領域を避け、透明な内部を検査する。 */
const TRIANGLE_INTERIOR_X: usize = 73;
const TRIANGLE_INTERIOR_Y: usize = 40;
const SHADOW_X: usize = 42;
const SHADOW_Y: usize = 42;
const WHITE: [u8; RGBA_CHANNELS] = [255, 255, 255, 255];
const MARKER_SUFFIX_SELECTOR: &str = r##"#fixture [id$="-tip"]"##;
const MARKER_ID_SELECTOR: &str = "#fixture #head-tip";
const MARKER_TEMPLATE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" id="fixture" width="100" height="80" viewBox="0 0 100 80"><style>#fixture .marker{fill:#aaa;stroke:#aaa}__SELECTOR__{fill:transparent!important;stroke:#aaa!important;stroke-width:2}</style><defs><marker id="head-tip" class="marker" markerWidth="10" markerHeight="10" refX="0" refY="5" markerUnits="userSpaceOnUse" orient="auto"><path d="M0 0L10 5L0 10Z"/></marker></defs><rect width="100" height="80" fill="white"/><path d="M10 40H70" stroke="#aaa" stroke-width="2" marker-end="url(#head-tip)"/></svg>"##;
const SHADOW_TEMPLATE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="80" viewBox="0 0 100 80"><style>.box{fill:#888;filter:drop-shadow(1px 2px 2px rgba(185,185,185,1))}__UNUSED__</style><rect width="100" height="80" fill="white"/><rect class="box" x="20" y="20" width="20" height="20"/></svg>"##;
const UNUSED_QUOTED_RULE: &str = r##"[data-label="unused"]{fill:red}"##;
const MULTIPLY_INTERIOR_X: usize = 30;
const MULTIPLY_INTERIOR_Y: usize = 30;
const INTERNAL_MULTIPLY_FILL: [u8; RGBA_CHANNELS] = [28, 28, 28, 255];
const MULTIPLY_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="80" viewBox="0 0 100 80"><rect width="100" height="80" fill="#202020"/><g style="mix-blend-mode:multiply"><rect x="20" y="20" width="20" height="20" fill="#e0e0e0"/></g></svg>"##;
const EXTERNAL_MULTIPLY_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="80" viewBox="0 0 100 80"><g style="mix-blend-mode:multiply"><rect x="20" y="20" width="20" height="20" fill="#e0e0e0"/></g></svg>"##;
const EXTERNAL_SOURCE_OVER_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="80" viewBox="0 0 100 80"><rect x="20" y="20" width="20" height="20" fill="#e0e0e0"/></svg>"##;
const EXTERNAL_ISOLATED_MULTIPLY_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="80" viewBox="0 0 100 80"><g style="isolation:isolate"><rect x="20" y="20" width="20" height="20" fill="#e0e0e0" style="mix-blend-mode:multiply"/></g></svg>"##;
const EXTERNAL_MULTIPLY_FILL: [u8; RGBA_CHANNELS] = [28, 28, 28, 255];
const EXTERNAL_SOURCE_OVER_FILL: [u8; RGBA_CHANNELS] = [224, 224, 224, 255];

#[test]
fn inline_svg_multiply_uses_external_html_backdrop_without_isolation() {
    with_inline_external_background_pixels(EXTERNAL_MULTIPLY_SVG, |actual| {
        assert_eq!(
            pixel_at(&actual, MULTIPLY_INTERIOR_X, MULTIPLY_INTERIOR_Y),
            Some(EXTERNAL_MULTIPLY_FILL.as_slice()),
            "inline SVG multiply must use the external HTML backdrop"
        );
    });
    with_inline_external_background_pixels(EXTERNAL_SOURCE_OVER_SVG, |actual| {
        assert_eq!(
            pixel_at(&actual, MULTIPLY_INTERIOR_X, MULTIPLY_INTERIOR_Y),
            Some(EXTERNAL_SOURCE_OVER_FILL.as_slice()),
            "source-over must leave the external HTML backdrop unchanged"
        );
    });
    with_inline_external_background_pixels(EXTERNAL_ISOLATED_MULTIPLY_SVG, |actual| {
        assert_eq!(
            pixel_at(&actual, MULTIPLY_INTERIOR_X, MULTIPLY_INTERIOR_Y),
            Some(EXTERNAL_SOURCE_OVER_FILL.as_slice()),
            "isolated multiply must not blend with the external HTML backdrop"
        );
    });
}

#[test]
fn inline_svg_multiply_uses_external_backdrop_inside_overflow_clip() {
    let html = format!(
        "<!doctype html><html><head><style>html,body{{margin:0;width:{WIDTH}px;height:{HEIGHT}px;background:#202020}}#capture{{width:{WIDTH}px;height:{HEIGHT}px;overflow:hidden}}</style></head><body><div id=\"capture\">{EXTERNAL_MULTIPLY_SVG}</div></body></html>"
    );
    with_inline_html(html, |actual| {
        assert_eq!(
            pixel_at(&actual, MULTIPLY_INTERIOR_X, MULTIPLY_INTERIOR_Y),
            Some(EXTERNAL_MULTIPLY_FILL.as_slice()),
            "inline SVG multiply must use the external backdrop inside overflow clipping"
        );
    });
}

fn with_inline_external_background_pixels(svg: &str, action: impl FnOnce(Vec<u8>)) {
    let html = format!(
        "<!doctype html><html><head><style>html,body{{margin:0;width:{WIDTH}px;height:{HEIGHT}px;background:#202020}}</style></head><body>{svg}</body></html>"
    );
    with_inline_html(html, action);
}

fn with_inline_html(html: String, action: impl FnOnce(Vec<u8>)) {
    let source = HtmlBrowserSource::new(html, "https://example.test/quoted-svg-css.html");
    with_success(source, "HTML source", |source| {
        let viewport = HtmlBrowserViewport::new(WIDTH, HEIGHT, 1.0);
        with_success(viewport, "viewport", |viewport| {
            with_success(
                HtmlRuntime.open(source, viewport),
                "HTML session",
                |session| {
                    with_closed_session_pixels(session, action);
                },
            );
        });
    });
}

fn with_closed_session_pixels(mut session: HtmlBrowserSession, action: impl FnOnce(Vec<u8>)) {
    let frame = session.latest_frame().map(|frame| {
        (
            frame.viewport.width,
            frame.viewport.height,
            frame.pixels.clone(),
        )
    });
    let close = session.close();
    assert!(
        close.is_ok(),
        "HTML session close: {:?}",
        close.as_ref().err()
    );
    assert!(frame.is_some(), "inline SVG frame missing");
    if let Some((width, height, pixels)) = frame {
        assert_eq!((width, height), (WIDTH, HEIGHT));
        assert_eq!(
            pixels.len(),
            WIDTH as usize * HEIGHT as usize * RGBA_CHANNELS
        );
        action(pixels);
    }
}

fn with_success<T, E>(result: Result<T, E>, context: &str, action: impl FnOnce(T)) {
    assert!(
        result.is_ok_and(|value| {
            action(value);
            true
        }),
        "{context}"
    );
}

#[path = "session_svg_style_inline_pixels_tests.rs"]
mod inline_pixels;
use inline_pixels::pixel_at;
