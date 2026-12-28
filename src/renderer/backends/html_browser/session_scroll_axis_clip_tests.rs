use self::scroll_axis_clip_support::{
    AxisCase, BLUE, CASES, HTML_TEMPLATE, LIME, MAGENTA, RED, SOURCE_ORIGIN, VIEWPORT_HEIGHT,
    VIEWPORT_WIDTH, WHITE,
};
use super::scroll_metrics_tests::pixel_at_content_css;
use super::{HtmlBrowserInput, HtmlBrowserSession, HtmlBrowserSource, HtmlBrowserViewport};

const RATIO_DEBUG_X: f32 = 5.5;
const INTERSECTION_DEBUG_X: f32 = 7.5;
const ROOT_DEBUG_X: f32 = 9.5;
const DEBUG_Y: f32 = 5.5;
const OBSERVER_PIXEL_X: f32 = 10.0;
const OBSERVER_PIXEL_Y: f32 = 10.0;
const CLICK_OFFSET: f32 = 5.0;
const CLICK_STATE_X: f32 = 25.0;

#[path = "session_scroll_axis_clip_support.rs"]
mod scroll_axis_clip_support;

type TestResult<T = ()> = Result<T, String>;

fn axis_html(case: &AxisCase) -> String {
    let replacements = [
        ("__PARENT_WIDTH__", case.parent_width.to_string()),
        ("__PARENT_HEIGHT__", case.parent_height.to_string()),
        ("__OVERFLOW_X__", case.overflow_x.to_owned()),
        ("__OVERFLOW_Y__", case.overflow_y.to_owned()),
        ("__CHILD_LEFT__", case.child_left.to_string()),
        ("__CHILD_TOP__", case.child_top.to_string()),
        ("__CHILD_WIDTH__", case.child_width.to_string()),
        ("__CHILD_HEIGHT__", case.child_height.to_string()),
        ("__ACTIVE_LEFT__", case.active_left.to_string()),
        ("__ACTIVE_TOP__", case.active_top.to_string()),
        ("__CLIPPED_LEFT__", case.clipped_left.to_string()),
        ("__CLIPPED_TOP__", case.clipped_top.to_string()),
        ("__CLICK_LEFT__", case.click_left.to_string()),
        ("__CLICK_TOP__", case.click_top.to_string()),
        (
            "__EXPECTED_INTERSECTION_RATIO__",
            case.expected_intersection_ratio.to_string(),
        ),
    ];
    let mut html = HTML_TEMPLATE.to_owned();
    for (token, value) in replacements {
        html = html.replace(token, &value);
    }
    html
}

fn open_axis_case(case: &AxisCase, scale: f32) -> TestResult<HtmlBrowserSession> {
    let source = HtmlBrowserSource::new(axis_html(case), SOURCE_ORIGIN)
        .map_err(|error| error.to_string())?;
    let viewport = HtmlBrowserViewport::new(
        (VIEWPORT_WIDTH * scale) as u32,
        (VIEWPORT_HEIGHT * scale) as u32,
        scale,
    )
    .map_err(|error| error.to_string())?;
    HtmlBrowserSession::new(source, viewport).map_err(|error| error.to_string())
}

fn dispatch_click(session: &mut HtmlBrowserSession, x: f32, y: f32, scale: f32) -> TestResult {
    for input in [
        HtmlBrowserInput::PointerDown {
            x: x * scale,
            y: y * scale,
            button: 0,
        },
        HtmlBrowserInput::PointerUp {
            x: x * scale,
            y: y * scale,
            button: 0,
        },
    ] {
        session
            .dispatch_input(input)
            .map_err(|error| error.to_string())?;
    }
    Ok(())
}

#[path = "session_scroll_axis_clip_visible_pixels_tests.rs"]
mod visible_pixels;
