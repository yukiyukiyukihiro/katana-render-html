use super::*;

#[test]
fn natural_svg_keeps_attribute_dimensions_in_body_and_centered_flex() -> TestResult {
    for html in [
        capture_html(NATURAL_SVG, false),
        capture_html(NATURAL_SVG, true),
        capture_auto_viewport_html(NATURAL_SVG),
    ] {
        assert_geometry(&html, 80.0, 50.0)?;
        let pixels = capture_pixels(&html)?;
        let (rgba, _) = pixels.as_chunks::<4>();
        let changed = rgba
            .iter()
            .filter(|pixel| **pixel != BACKGROUND_RGBA)
            .count();
        assert!(changed >= 4_000, "natural SVG lost visible area: {changed}");
        assert!(rgba.contains(&[255, 0, 0, 255]));
        assert!(rgba.contains(&[0, 0, 255, 255]));
    }
    Ok(())
}

#[test]
fn percentage_svg_obeys_maximum_width_inside_centered_flex() -> TestResult {
    let html = capture_html(PERCENT_SVG, true);
    assert_geometry(&html, 600.406_25, 380.0)?;
    let red = aspect_ratio_tests::red_pixel_count(&html)?;
    assert!(red > 220_000, "percentage SVG lost visible area: {red}");
    Ok(())
}

#[test]
fn percentage_svg_uses_default_intrinsic_width_in_nested_auto_flex() -> TestResult {
    let html = capture_auto_viewport_html(PERCENT_SVG);
    assert_geometry(&html, 300.0, PERCENT_AUTO_HEIGHT)
}

#[test]
fn embedded_svg_auto_margins_position_the_resolved_width() -> TestResult {
    let cases = [
        (320, "80", "margin:0 auto", 120.0, 80.0),
        (320, "80", "margin-left:auto;margin-right:0", 240.0, 80.0),
        (320, "80", "margin-left:0;margin-right:auto", 0.0, 80.0),
        (320, "80", "margin-left:12px;margin-right:20px", 12.0, 80.0),
        (320, "100%", "max-width:120px;margin:0 auto", 100.0, 120.0),
        (60, "80", "margin:0 auto", 0.0, 60.0),
    ];
    for (host_width, svg_width, style, expected_x, expected_width) in cases {
        let styled_svg = NATURAL_SVG.replacen(
            "width=\"80\" height=\"50\"",
            &format!("width=\"{svg_width}\" height=\"50\" style=\"{style}\""),
            1,
        );
        let html = format!(
            "<style>html,body{{margin:0}}</style><div style=\"width:{host_width}px\">{styled_svg}</div>"
        );
        assert_eq!(
            rendered_svg_x_and_width(&html)?,
            (expected_x, expected_width)
        );
    }
    Ok(())
}

#[test]
fn explicit_css_height_takes_priority_over_svg_height_attribute() -> TestResult {
    let svg = NATURAL_SVG.replacen(
        "width=\"80\" height=\"50\"",
        "width=\"80\" height=\"50\" style=\"width:160px;height:30px\"",
        1,
    );
    assert_geometry(&capture_html(&svg, true), 160.0, 30.0)
}

#[test]
fn maximum_width_does_not_expand_svg_natural_dimensions() -> TestResult {
    let svg = NATURAL_SVG.replacen(
        "width=\"80\" height=\"50\"",
        "width=\"80\" height=\"50\" style=\"max-width:160px\"",
        1,
    );
    assert_geometry(&capture_html(&svg, false), 80.0, 50.0)
}

pub(super) fn capture_html(svg: &str, flex: bool) -> String {
    let content = if flex {
        format!("<main class=capture><div class=viewport>{svg}</div></main>")
    } else {
        svg.to_owned()
    };
    capture_document(
        content,
        format!(
            "width:{SVG_VIEWPORT_WIDTH}px;height:{SVG_VIEWPORT_HEIGHT}px;display:flex;align-items:center;justify-content:center"
        ),
        format!("max-width:{SVG_VIEWPORT_WIDTH}px;max-height:{SVG_VIEWPORT_HEIGHT}px"),
    )
}

fn capture_auto_viewport_html(svg: &str) -> String {
    capture_document(
        format!("<main class=capture><div class=viewport>{svg}</div></main>"),
        "display:flex;align-items:center;justify-content:center".to_owned(),
        String::new(),
    )
}

pub(super) fn assert_geometry(html: &str, width: f32, height: f32) -> TestResult {
    let root = rendered_svg_document(html)?;
    let svg = find_svg(&root).ok_or("missing embedded SVG")?;
    for (name, expected) in [("width", width), ("height", height)] {
        let actual = svg
            .attributes
            .get(name)
            .ok_or("missing SVG dimension")?
            .parse::<f32>()?;
        assert!(
            (actual - expected).abs() < 0.001,
            "SVG {name}={actual}, expected {expected}"
        );
    }
    Ok(())
}

fn rendered_svg_x_and_width(html: &str) -> TestResult<(f32, f32)> {
    let root = rendered_svg_document(html)?;
    let svg = find_svg(&root).ok_or("missing embedded SVG")?;
    let x = svg_coordinate(svg, "x")?;
    let width = svg_coordinate(svg, "width")?;
    Ok((x, width))
}

fn rendered_svg_document(html: &str) -> TestResult<Element> {
    let document = HtmlDocument::parse(html);
    let nodes = document.interactive_nodes_with_styles(&HashMap::new());
    let viewport = HtmlBrowserViewport::new(CAPTURE_WIDTH, CAPTURE_HEIGHT, 1.0)?;
    let layout = HtmlLayoutRenderer::render(&nodes, viewport, 0.0, &HashMap::new(), None)?;
    Ok(Element::parse(layout.svg.as_bytes())?)
}
