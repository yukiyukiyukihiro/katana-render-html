use super::*;

#[test]
fn overflow_modes_include_floats_except_clip() -> Result<(), String> {
    for (style, expected_height) in [
        ("overflow:hidden", FLOAT_HEIGHT),
        ("overflow:auto", FLOAT_HEIGHT),
        ("overflow:scroll", FLOAT_HEIGHT),
        ("overflow:clip", 0.0),
    ] {
        let document = isolated_document(style);
        let mut session = start(&document)?;
        assert_containing_geometry(&mut session, "parent", "after", 0.0, expected_height)?;
    }
    Ok(())
}

#[test]
fn normal_block_auto_height_does_not_contain_float() -> Result<(), String> {
    let document = isolated_document("");
    let mut session = start(&document)?;

    assert_containing_geometry(&mut session, "parent", "after", 0.0, 0.0)
}

#[test]
fn explicit_height_overrides_bfc_float_bottom() -> Result<(), String> {
    let document = isolated_document("overflow:hidden;height:20px");
    let mut session = start(&document)?;

    assert_containing_geometry(&mut session, "parent", "after", 0.0, EXPLICIT_HEIGHT)
}

#[test]
fn bfc_float_height_survives_percentage_width_resize() -> Result<(), String> {
    let document = isolated_document("overflow:hidden;width:50%");
    let mut session = start(&document)?;
    assert_resized_geometry(&mut session, INITIAL_PERCENT_WIDTH)?;

    let viewport = HtmlBrowserViewport::new(RESIZED_VIEWPORT_WIDTH, VIEWPORT_HEIGHT, 1.0)
        .map_err(|error| error.to_string())?;
    session
        .resize(viewport)
        .map_err(|error| error.to_string())?;
    assert_resized_geometry(&mut session, RESIZED_PERCENT_WIDTH)
}

fn isolated_document(parent_style: &str) -> String {
    format!(
        "<style>html,body{{margin:0}}#parent{{width:100px;{parent_style}}}\
         #child{{float:left;width:20px;height:40px}}#after{{height:1px}}</style>\
         <div id=parent><div id=child></div></div><div id=after></div>"
    )
}

pub(super) fn start(html: &str) -> Result<HtmlInteractiveSession, String> {
    let source = HtmlBrowserSource::new(html, "https://example.test/bfc.html")
        .map_err(|error| error.to_string())?;
    let viewport = HtmlBrowserViewport::new(VIEWPORT_WIDTH, VIEWPORT_HEIGHT, 1.0)
        .map_err(|error| error.to_string())?;
    HtmlInteractiveSession::start(source, viewport).map_err(|error| error.to_string())
}

pub(super) fn assert_containing_geometry(
    session: &mut HtmlInteractiveSession,
    parent_id: &str,
    after_id: &str,
    expected_y: f32,
    expected_height: f32,
) -> Result<(), String> {
    let parent = element_box(session, parent_id)?;
    let after = element_box(session, after_id)?;

    let expected_after_y = expected_y + expected_height;
    if close(parent.y, expected_y)
        && close(parent.height, expected_height)
        && close(after.y, expected_after_y)
    {
        Ok(())
    } else {
        Err(format!(
            "{parent_id}: expected y={expected_y}, height={expected_height}; got y={}, height={}; \
             {after_id}: expected y={expected_after_y}, got y={}",
            parent.y, parent.height, after.y
        ))
    }
}

fn assert_resized_geometry(
    session: &mut HtmlInteractiveSession,
    expected_width: f32,
) -> Result<(), String> {
    let parent = element_box(session, "parent")?;
    let after = element_box(session, "after")?;
    if close(parent.width, expected_width)
        && close(parent.height, FLOAT_HEIGHT)
        && close(after.y, FLOAT_HEIGHT)
    {
        Ok(())
    } else {
        Err(format!(
            "resize: expected parent width={expected_width}, height={FLOAT_HEIGHT}, after y={FLOAT_HEIGHT}; \
             got parent width={}, height={}, after y={}",
            parent.width, parent.height, after.y
        ))
    }
}

pub(super) fn assert_positioned_geometry(
    session: &mut HtmlInteractiveSession,
    parent_id: &str,
    child_id: &str,
    expected_y: f32,
) -> Result<(), String> {
    let parent = element_box(session, parent_id)?;
    let child = element_box(session, child_id)?;
    if close(parent.y, expected_y)
        && close(parent.width, 100.0)
        && close(parent.height, FLOAT_HEIGHT)
        && close(child.y, expected_y)
        && close(child.height, FLOAT_HEIGHT)
    {
        Ok(())
    } else {
        Err(format!(
            "{parent_id}: expected (y={expected_y}, width=100, height={FLOAT_HEIGHT}); got \
             (y={}, width={}, height={}); {child_id}: expected (y={expected_y}, height={FLOAT_HEIGHT}); \
             got (y={}, height={})",
            parent.y, parent.width, parent.height, child.y, child.height
        ))
    }
}

fn close(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() < POSITION_EPSILON
}
