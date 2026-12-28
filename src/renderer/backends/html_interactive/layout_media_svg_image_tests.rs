use super::*;

#[test]
fn image_without_a_source_does_not_emit_svg_image_content() -> TestResult {
    let svg = render_media_svg(&[media_element("img", Vec::new())])?;
    assert!(!svg.contains("<image"));
    Ok(())
}

#[test]
fn data_png_uses_natural_dimensions_instead_of_the_default_image_box() -> TestResult {
    let image = media_element("img", vec![(
        "src".to_string(),
        "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=".to_string(),
    )]);
    let svg = render_media_svg(&[image])?;
    assert!(svg.contains(r#"width="1" height="1""#), "{svg}");
    Ok(())
}

#[test]
fn html_image_with_zero_png_intrinsic_dimension_uses_default_box() -> TestResult {
    use base64::Engine as _;

    let header = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0\0\0\0\0\0\x01";
    let source = format!(
        "<div style=\"width:160px\"><img src=\"data:image/png;base64,{}\"></div>",
        base64::engine::general_purpose::STANDARD.encode(header)
    );
    let document = crate::renderer::backends::html_document::HtmlDocument::parse(&source);
    let nodes = document.interactive_nodes_with_styles(&HashMap::new());
    let markup = render_media_svg(&nodes)?;
    let svg = roxmltree::Document::parse(&markup).map_err(|error| error.to_string())?;
    let image = svg
        .descendants()
        .find(|node| node.has_tag_name("image"))
        .ok_or("image missing from layout")?;
    assert_eq!(image.attribute("width"), Some("160"));
    assert_eq!(image.attribute("height"), Some("160"));
    Ok(())
}

#[test]
fn data_png_preserves_natural_ratio_under_width_and_height_constraints() {
    let browser_default =
        crate::renderer::backends::html_interactive::style::CssStyle::browser_default();
    let constrained = crate::renderer::backends::html_interactive::style::CssStyle::from_attributes(
        &[(
            "style".to_string(),
            "max-width: 100%; max-height: 400px".to_string(),
        )],
        &browser_default,
    );

    let (width, height) = image_box_size(
        "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAACBAAAAfd",
        1_200.0,
        &constrained,
    );

    assert!((width - 410.134_12).abs() < 0.001, "{width}");
    assert_eq!(height, 400.0);
    assert!((width / height - 2_064.0 / 2_013.0).abs() < 0.0001);
}

#[test]
fn embedded_svg_without_serialized_markup_does_not_emit_svg_content() -> TestResult {
    let svg = render_media_svg(&[media_element("svg", Vec::new())])?;
    assert_eq!(svg.matches("<svg").count(), 1);
    Ok(())
}

fn render_media_svg(nodes: &[HtmlDocumentNode]) -> TestResult<String> {
    let viewport = HtmlBrowserViewport::new(TEST_VIEWPORT_WIDTH, TEST_VIEWPORT_HEIGHT, 1.0)
        .map_err(|error| error.to_string())?;
    Ok(HtmlLayoutRenderer::render(nodes, viewport, 0.0, &HashMap::new(), None)?.svg)
}

fn media_element(tag: &str, attributes: Vec<(String, String)>) -> HtmlDocumentNode {
    HtmlDocumentNode::Element {
        node_id: 1,
        tag: tag.to_string(),
        attributes,
        children: Vec::new(),
    }
}

#[test]
fn embedded_svg_sizing_keeps_explicit_height_when_width_is_constrained() {
    let attributes = vec![
        ("width".to_string(), "400".to_string()),
        ("height".to_string(), "200".to_string()),
        ("viewbox".to_string(), "0 0 400 200".to_string()),
    ];
    let unconstrained =
        crate::renderer::backends::html_interactive::style::CssStyle::browser_default();
    let constrained = crate::renderer::backends::html_interactive::style::CssStyle::from_attributes(
        &[("style".to_string(), "max-width: 120px".to_string())],
        &unconstrained,
    );

    assert_eq!(
        embedded_svg_size(&attributes, 300.0, &unconstrained),
        (300.0, 200.0)
    );
    /* WHY: SVG2のheight属性はpresentation hintであり、max-widthでは変更されない。 */
    assert_eq!(
        embedded_svg_size(&attributes, 300.0, &constrained),
        (120.0, 200.0)
    );
}

#[test]
fn embedded_svg_auto_height_preserves_view_box_ratio_and_css_constraints() {
    let unconstrained =
        crate::renderer::backends::html_interactive::style::CssStyle::browser_default();
    let constrained = crate::renderer::backends::html_interactive::style::CssStyle::from_attributes(
        &[("style".to_string(), "max-width: 120px".to_string())],
        &unconstrained,
    );
    let attributes = vec![
        ("width".to_string(), "400".to_string()),
        ("viewbox".to_string(), "0 0 400 200".to_string()),
    ];
    assert_eq!(
        embedded_svg_size(&attributes, 300.0, &unconstrained),
        (300.0, 150.0)
    );
    assert_eq!(
        embedded_svg_size(
            &[("viewbox".to_string(), "0 0 400 200".to_string())],
            300.0,
            &unconstrained,
        ),
        (300.0, 150.0)
    );
    let constrained_size = embedded_svg_size(&attributes, 300.0, &constrained);
    assert_eq!(constrained_size.0, 120.0);
    assert!((constrained_size.1 - 60.0).abs() < 0.0001);
}
