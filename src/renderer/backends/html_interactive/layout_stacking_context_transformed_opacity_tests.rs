use super::*;

#[test]
fn transformed_context_rotates_deferred_child_paint_and_boxes_once() -> TestResult {
    let child = element(
        2,
        "position:absolute;left:10px;top:20px;width:20px;height:10px;background:red;z-index:1",
        vec![],
    );
    let root = element(
        1,
        "position:relative;width:100px;height:100px;transform:rotate(90deg)",
        vec![child],
    );
    let (layout, pixels) = render_pixels(root)?;
    assert_eq!(
        pixel(
            &pixels,
            ROTATED_CHILD_PAINT_SAMPLE_X,
            ROTATED_CHILD_PAINT_SAMPLE_Y
        )?,
        [255, 0, 0, 255]
    );
    assert_eq!(pixel(&pixels, 15, 25)?, [255, 255, 255, 255]);
    let child = layout
        .element_boxes
        .iter()
        .find(|item| item.node_id == 2)
        .ok_or("child geometry must exist")?;
    assert_eq!(child.transformed_axis_aligned(), (70.0, 10.0, 10.0, 20.0));
    Ok(())
}

#[test]
fn transformed_opacity_context_rotates_and_composites_real_child_paint_once() -> TestResult {
    let (layout, pixels) = render_pixels(transformed_opacity_fixture())?;
    assert_transformed_opacity_pixels(&pixels)?;
    assert_eq!(layout.svg.matches("opacity=\"0.5\"").count(), 1);
    let child_box = layout
        .element_boxes
        .iter()
        .find(|item| item.node_id == 2)
        .ok_or("child geometry must exist")?;
    assert_eq!(
        child_box.transformed_axis_aligned(),
        (70.0, 10.0, 10.0, 20.0)
    );
    Ok(())
}

fn transformed_opacity_fixture() -> Node {
    let child = element(
        2,
        "position:absolute;left:10px;top:20px;width:20px;height:10px;background:red;z-index:1",
        vec![],
    );
    element(
        1,
        "position:relative;width:100px;height:100px;opacity:.5;transform:rotate(90deg)",
        vec![child],
    )
}

fn assert_transformed_opacity_pixels(pixels: &resvg::tiny_skia::Pixmap) -> TestResult {
    let transformed = pixel(
        pixels,
        ROTATED_CHILD_PAINT_SAMPLE_X,
        ROTATED_CHILD_PAINT_SAMPLE_Y,
    )?;
    assert_eq!(transformed[0], 255);
    assert!((126..=129).contains(&transformed[1]));
    assert!((126..=129).contains(&transformed[2]));
    assert_eq!(transformed[3], 255);
    assert_eq!(pixel(pixels, 15, 25)?, [255, 255, 255, 255]);
    Ok(())
}

#[test]
fn opacity_context_composites_overlapping_z_children_as_one_group() -> TestResult {
    let red = element(
        2,
        "position:absolute;left:10px;top:10px;width:30px;height:30px;background:red;z-index:1",
        vec![],
    );
    let blue = element(
        3,
        "position:absolute;left:25px;top:10px;width:30px;height:30px;background:blue;z-index:2",
        vec![],
    );
    let root = element(
        1,
        "position:relative;width:100px;height:100px;opacity:.5",
        vec![red, blue],
    );
    let (layout, pixels) = render_pixels(root)?;
    let overlap = pixel(&pixels, 30, 20)?;
    assert_eq!(overlap[2..], [255, 255]);
    assert!((126..=129).contains(&overlap[0]));
    assert!((126..=129).contains(&overlap[1]));
    assert_eq!(pixel(&pixels, 50, 20)?, overlap);
    assert_eq!(layout.svg.matches("opacity=\"0.5\"").count(), 1);
    Ok(())
}

#[test]
fn context_does_not_capture_prior_sibling_deferred_paint() -> TestResult {
    let prior = element(
        2,
        "position:absolute;left:10px;top:10px;width:40px;height:40px;background:red;z-index:9",
        vec![],
    );
    let child = element(
        4,
        "position:absolute;left:10px;top:10px;width:40px;height:40px;background:blue;z-index:1",
        vec![],
    );
    let later = element(
        3,
        "position:absolute;left:0;top:0;width:80px;height:80px;opacity:.5",
        vec![child],
    );
    let root = element(
        1,
        "position:relative;width:100px;height:100px",
        vec![prior, later],
    );
    let (_, pixels) = render_pixels(root)?;
    assert_eq!(pixel(&pixels, 20, 20)?, [255, 0, 0, 255]);
    Ok(())
}
