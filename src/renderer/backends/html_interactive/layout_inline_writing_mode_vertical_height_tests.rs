use super::*;

pub(super) fn positions_for_source(html: &str) -> Result<Vec<Position>, String> {
    let mut document = HtmlDocument::parse(html);
    let ids = character_ids(&mut document)?;
    let nodes = document.interactive_nodes_with_styles(&HashMap::new());
    let layout = HtmlLayoutRenderer::render(&nodes, viewport(), 0.0, &HashMap::new(), None)?;
    ids.into_iter()
        .map(|id| {
            let item = layout
                .element_boxes
                .iter()
                .find(|item| item.node_id == id)
                .ok_or_else(|| format!("missing character geometry for {id}"))?;
            Ok(Position {
                x: item.x,
                y: item.y,
            })
        })
        .collect()
}

#[test]
fn stretched_flex_child_uses_its_used_height_for_vertical_wrapping() -> Result<(), String> {
    let html = "<style>html,body{margin:0}</style><div style='display:flex;height:40px;align-items:stretch'><div style='writing-mode:vertical-rl;text-orientation:upright;font-size:20px;line-height:20px'><span id=a>日</span><span id=b>本</span><span id=c>語</span><span id=d>文</span></div></div>";
    let positions = positions_for_source(html)?;
    const TOLERANCE: f32 = 1.0;
    assert!((positions[0].x - positions[1].x).abs() < TOLERANCE);
    assert!(positions[2].x < positions[0].x);
    assert!((positions[2].y - positions[0].y).abs() < TOLERANCE);
    Ok(())
}

#[test]
fn auto_height_vertical_container_keeps_text_in_flow() -> Result<(), String> {
    let html = "<style>html,body{margin:0}</style><div id=vertical style='writing-mode:vertical-rl;text-orientation:upright;width:160px;font-size:20px;line-height:20px'><span id=a>日</span><span id=b>本</span><span id=c>語</span><span id=d>文</span></div>";
    let positions = positions_for_source(html)?;
    const TOLERANCE: f32 = 1.0;
    for pair in positions.windows(2) {
        assert!((pair[1].x - pair[0].x).abs() < TOLERANCE, "{positions:?}");
        assert!(pair[1].y > pair[0].y, "{positions:?}");
    }

    let (width, height, svg) = vertical_container_output(html)?;
    assert_eq!(width, 160.0);
    assert!(height >= positions[3].y - positions[0].y + 20.0);
    assert!(svg.contains("<text "), "vertical text should be painted");
    Ok(())
}

#[test]
fn absolute_auto_height_vertical_container_uses_its_positioned_box() -> Result<(), String> {
    let (width, height, svg) = vertical_container_output(
        "<style>html,body{margin:0}</style><div style='position:relative;width:120px;height:100px'><div id=vertical style='position:absolute;left:0;right:0;top:0;writing-mode:vertical-rl;text-orientation:upright;font-size:20px;line-height:20px'>日本語文</div></div>",
    )?;
    assert_eq!(width, 120.0);
    assert!(height > 0.0);
    assert!(
        svg.contains("<text "),
        "absolute vertical text should be painted"
    );
    Ok(())
}

#[test]
fn nested_vertical_wrapper_height_constrains_intrinsic_plan() -> Result<(), String> {
    let html = "<style>html,body{margin:0}</style><div id=vertical style='writing-mode:vertical-rl;font-size:20px;line-height:20px'><div><div style='height:40px'><span>日本語文</span></div></div></div>";
    let (width, height, svg) = vertical_container_output(html)?;
    assert!(
        width > 0.0,
        "nested vertical content should have width: {width}"
    );
    assert!(
        height >= 40.0,
        "nested height should be preserved: {height}"
    );
    assert!(
        svg.contains("<text "),
        "nested vertical text should be painted"
    );
    Ok(())
}

#[test]
fn flex_vertical_wrapper_uses_nested_height_for_two_character_columns() -> Result<(), String> {
    let html = "<style>html,body{margin:0}</style><div style='display:flex'><div id=vertical style='writing-mode:vertical-rl;text-orientation:upright;font-size:20px;line-height:20px'><div><div style='height:40px'><span id=a>日</span><span id=b>本</span><span id=c>語</span><span id=d>文</span></div></div></div></div>";
    let positions = positions_for_source(html)?;
    const TOLERANCE: f32 = 1.0;
    assert!(
        (positions[0].x - positions[1].x).abs() < TOLERANCE,
        "{positions:?}"
    );
    assert!(positions[1].y > positions[0].y, "{positions:?}");
    assert!(positions[2].x < positions[0].x, "{positions:?}");
    assert!(
        (positions[2].x - positions[3].x).abs() < TOLERANCE,
        "{positions:?}"
    );
    assert!(positions[3].y > positions[2].y, "{positions:?}");

    let (width, height, svg) = vertical_container_output(html)?;
    assert!(
        width > 0.0,
        "nested flex content should have width: {width}"
    );
    assert!(
        height >= 40.0,
        "nested height should be preserved: {height}"
    );
    assert!(svg.contains("<text "), "vertical text should be painted");
    Ok(())
}

pub(super) fn viewport() -> HtmlBrowserViewport {
    HtmlBrowserViewport {
        width: VIEWPORT_WIDTH,
        height: VIEWPORT_HEIGHT,
        device_scale_factor: 1.0,
    }
}

#[test]
fn vertical_auto_width_is_reported_to_the_consumer() -> Result<(), String> {
    let (width, height, _) = vertical_container_output(
        "<style>body{margin:0}</style><div id=vertical style='writing-mode:vertical-rl;text-orientation:upright;height:40px;padding:8px;border:1px solid;font-size:20px;line-height:20px'>日本語文</div>",
    )?;
    assert_eq!((width, height), (VERTICAL_BOX_WIDTH, VERTICAL_BOX_HEIGHT));
    Ok(())
}

fn vertical_container_output(html: &str) -> Result<(f32, f32, String), String> {
    let mut document = HtmlDocument::parse(html);
    let id = document
        .get_element_by_id("vertical")
        .ok_or("missing container")?;
    let nodes = document.interactive_nodes_with_styles(&HashMap::new());
    let layout = HtmlLayoutRenderer::render(&nodes, viewport(), 0.0, &HashMap::new(), None)?;
    let bounds = layout
        .element_boxes
        .iter()
        .find(|entry| entry.node_id == id)
        .ok_or("missing rendered container")?;
    Ok((bounds.width, bounds.height, layout.svg))
}
