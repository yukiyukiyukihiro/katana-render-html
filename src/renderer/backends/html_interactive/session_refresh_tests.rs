const VIEWPORT_WIDTH: u32 = 160;
const VIEWPORT_HEIGHT: u32 = 120;
const SCROLL_DELTA: f32 = 60.0;
const POINTER_COORD: f32 = 50.0;
const RGBA_CHANNELS: usize = 4;

use super::super::tests::test_error;
use super::HtmlInteractiveSession;
use crate::renderer::backends::html_browser::{
    HtmlBrowserFrame, HtmlBrowserInput, HtmlBrowserScrollMetrics, HtmlBrowserSource,
    HtmlBrowserViewport,
};

fn session() -> Result<HtmlInteractiveSession, String> {
    let html = r#"<style>html,body{margin:0}#target{width:500px;height:500px;background:#246}</style>
        <div id="target"></div><script>window.ready = true;</script>"#;
    let source = HtmlBrowserSource::new(html, "https://example.test/refresh-contract.html")
        .map_err(test_error)?;
    let viewport =
        HtmlBrowserViewport::new(VIEWPORT_WIDTH, VIEWPORT_HEIGHT, 1.0).map_err(test_error)?;
    let mut session = HtmlInteractiveSession::start(source, viewport).map_err(test_error)?;
    for input in [
        HtmlBrowserInput::Scroll {
            delta_x: SCROLL_DELTA,
            delta_y: SCROLL_DELTA,
        },
        HtmlBrowserInput::PointerMove {
            x: POINTER_COORD,
            y: POINTER_COORD,
        },
    ] {
        session.dispatch_input(input).map_err(test_error)?;
    }
    Ok(session)
}
fn metrics(session: &HtmlInteractiveSession) -> Result<HtmlBrowserScrollMetrics, String> {
    session
        .latest_scroll_metrics()
        .copied()
        .ok_or_else(|| "scroll metrics missing".to_owned())
}

#[test]
fn unchanged_refresh_keeps_pixels_scroll_axes_and_hover_target() -> Result<(), String> {
    let mut session = session()?;
    let mut frame = session.take_frame().ok_or("initial frame missing")?;
    let before = frame.clone();
    let address = frame.pixels.as_ptr();
    let mut expected = metrics(&session)?;
    let hovered = session.hovered_nodes.clone();
    assert!(!hovered.is_empty());
    assert!(expected.scroll_x > 0.0 && expected.scroll_y > 0.0);
    assert!(session.last_raster.is_some());

    assert!(
        session
            .refresh_preserving_frame(&mut frame)
            .map_err(test_error)?
    );
    assert_eq!(frame.generation, before.generation + 1);
    assert_eq!(frame.pixels.as_ptr(), address);
    assert!(frame.pixels == before.pixels);
    expected.generation = frame.generation;
    assert_eq!(metrics(&session)?, expected);
    assert_eq!(session.hovered_nodes, hovered);
    Ok(())
}

#[test]
fn changing_clipped_content_repaints_the_existing_backing() -> Result<(), String> {
    let source = clipped_source()?;
    let viewport = HtmlBrowserViewport::new(160, 120, 1.0).map_err(test_error)?;
    let mut session = HtmlInteractiveSession::start(source, viewport).map_err(test_error)?;
    let mut frame = session.take_frame().ok_or("initial frame missing")?;
    let address = frame.pixels.as_ptr();
    let generation = frame.generation;
    let before = frame.pixels.clone();
    session.runtime.observe_feature_state(
        "(document.getElementById('tile').setAttribute('fill','#d24'), true)",
    )?;
    assert_clipped_layout(&mut session)?;
    assert!(
        session
            .refresh_preserving_frame(&mut frame)
            .map_err(test_error)?
    );
    assert_repainted_frame(&mut session, &frame, generation, address, &before);
    Ok(())
}

fn clipped_source() -> Result<HtmlBrowserSource, String> {
    HtmlBrowserSource::new(
        r##"<body style="margin:0"><svg xmlns="http://www.w3.org/2000/svg" width="80" height="40">
        <defs><clipPath id="left" clipPathUnits="objectBoundingBox">
          <rect width="0.5" height="1"/>
        </clipPath></defs>
        <g clip-path="url(#left)"><rect id="tile" width="80" height="40" fill="#246"/></g>
        <svg x="10" y="10" width="20" height="20" transform="translate(3 2) rotate(5 20 20)">
          <rect width="20" height="20" fill="#e0e0e0" style="mix-blend-mode:multiply"/>
        </svg>
        </svg><script>window.ready = true;</script></body>"##,
        "https://example.test/refresh-clip.html",
    )
    .map_err(test_error)
}

fn assert_repainted_frame(
    session: &mut HtmlInteractiveSession,
    frame: &HtmlBrowserFrame,
    generation: u64,
    address: *const u8,
    before: &[u8],
) {
    assert_eq!(frame.generation, generation + 1);
    assert_eq!(frame.pixels.as_ptr(), address);
    assert!(frame.pixels != before);
    let (pixels, remainder) = frame.pixels.as_chunks::<RGBA_CHANNELS>();
    assert!(remainder.is_empty());
    assert!(pixels.contains(&[221, 34, 68, 255]));
    assert!(session.take_frame().is_none());
}

fn assert_clipped_layout(session: &mut HtmlInteractiveSession) -> Result<(), String> {
    let layout = session.layout().map_err(test_error)?;
    assert!(layout.svg.contains(r#"clipPathUnits="objectBoundingBox""#));
    assert!(layout.svg.contains("mix-blend-mode:multiply"));
    Ok(())
}

#[test]
fn changed_dom_invalidates_pixels_before_the_next_stable_refresh() -> Result<(), String> {
    let mut session = session()?;
    let mut frame = session.take_frame().ok_or("initial frame missing")?;
    let initial = frame.pixels.clone();
    let mut expected = metrics(&session)?;
    let hovered = session.hovered_nodes.clone();

    session.runtime.observe_feature_state(
        "(document.getElementById('target').setAttribute('style','background:#d24'), true)",
    )?;
    /* WHY: 描画中に失敗し得る経路では、公開中の画素を保持して新しいフレームを返す。 */
    let generation = frame.generation;
    frame = refresh_changed_frame(&mut session, frame, &initial, generation)?;
    assert_eq!(frame.generation, generation + 1);
    assert!(frame.pixels != initial);
    assert_eq!(frame.pixels.get(..4), Some([221, 34, 68, 255].as_slice()));
    let changed = frame.clone();
    assert!(
        session
            .refresh_preserving_frame(&mut frame)
            .map_err(test_error)?
    );
    assert_eq!(frame.generation, changed.generation + 1);
    assert!(frame.pixels == changed.pixels);
    expected.generation += 2;
    assert_eq!(metrics(&session)?, expected);
    assert_eq!(session.hovered_nodes, hovered);
    Ok(())
}

fn refresh_changed_frame(
    session: &mut HtmlInteractiveSession,
    mut frame: HtmlBrowserFrame,
    initial: &[u8],
    generation: u64,
) -> Result<HtmlBrowserFrame, String> {
    if session
        .refresh_preserving_frame(&mut frame)
        .map_err(test_error)?
    {
        assert!(session.take_frame().is_none());
    } else {
        assert!(frame.pixels == initial);
        assert_eq!(frame.generation, generation);
        frame = session.take_frame().ok_or("replacement frame missing")?;
    }
    Ok(frame)
}

#[path = "session_refresh_provenance_tests.rs"]
mod provenance;
