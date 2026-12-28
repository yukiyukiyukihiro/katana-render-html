use super::super::layout::HtmlLayoutRenderer;
use super::{
    embedded_svg_size, image_box_size, inherit_svg_text_style, parse_svg_length, parse_view_box,
    position_embedded_svg,
};
use crate::renderer::backends::html_browser::HtmlBrowserViewport;
use crate::renderer::backends::html_document::HtmlDocumentNode;
use crate::renderer::backends::html_document::{
    EMBEDDED_SVG_HEIGHT_PLACEHOLDER, EMBEDDED_SVG_WIDTH_PLACEHOLDER, EMBEDDED_SVG_X_PLACEHOLDER,
    EMBEDDED_SVG_Y_PLACEHOLDER,
};
use std::collections::HashMap;

type TestResult<T = ()> = Result<T, String>;
const TEST_VIEWPORT_WIDTH: u32 = 320;
const TEST_VIEWPORT_HEIGHT: u32 = 240;
const TEXT_SVG_WIDTH: u32 = 160;
const TEXT_SVG_HEIGHT: u32 = 48;

#[test]
fn embedded_svg_parsers_and_positioning_reject_invalid_dimensions() {
    assert_eq!(parse_svg_length("50%", 200.0), Some(100.0));
    assert_eq!(parse_svg_length("20px", 200.0), Some(20.0));
    assert_eq!(parse_svg_length("-1", 200.0), None);
    assert_eq!(parse_svg_length("NaN", 200.0), None);
    assert_eq!(parse_view_box("0 0 120 80"), Some((0.0, 0.0, 120.0, 80.0)));
    assert_eq!(parse_view_box("0 0 0 80"), None);
    assert_eq!(parse_view_box("invalid"), None);

    let markup = format!(
        "<svg x=\"{EMBEDDED_SVG_X_PLACEHOLDER}\" y=\"{EMBEDDED_SVG_Y_PLACEHOLDER}\" width=\"{EMBEDDED_SVG_WIDTH_PLACEHOLDER}\" height=\"{EMBEDDED_SVG_HEIGHT_PLACEHOLDER}\"></svg>"
    );
    assert_eq!(
        position_embedded_svg(&markup, 1.0, 2.0, 30.0, 40.0),
        "<svg x=\"1\" y=\"2\" width=\"30\" height=\"40\"></svg>"
    );
}

#[test]
fn embedded_svg_inherits_parent_font_without_rewriting_explicit_child_font() -> TestResult {
    let mut style = crate::renderer::backends::html_interactive::style::CssStyle::browser_default();
    style.font_family = "Noto Sans, sans-serif".to_string();
    style.font_size = 18.0;
    style.font_weight = 700;
    style.italic = true;
    let markup = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{TEXT_SVG_WIDTH}" height="{TEXT_SVG_HEIGHT}"><text x="4" y="24">Parent</text><text x="4" y="44" font-family="monospace">Child</text></svg>"#
    );

    let wrapped = inherit_svg_text_style(&markup, &style);
    assert_inherited_font_attributes(&wrapped)?;
    assert!(wrapped.contains(markup.as_str()));
    assert!(wrapped.contains(r#"font-family="monospace""#));
    let document = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{TEXT_SVG_WIDTH}" height="{TEXT_SVG_HEIGHT}">{wrapped}</svg>"#
    );
    let raster =
        crate::markdown::svg_rasterize::SvgRasterizeOps::rasterize_html_svg(&document, 1.0)
            .map_err(|error| error.to_string())?;
    assert!(
        raster
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .any(|pixel| pixel[3] != 0)
    );
    Ok(())
}

fn assert_inherited_font_attributes(markup: &str) -> TestResult {
    let wrapper = xmltree::Element::parse(markup.as_bytes()).map_err(|error| error.to_string())?;
    assert_eq!(wrapper.name, "g");
    for (attribute, expected) in [
        ("font-family", "Noto Sans, sans-serif"),
        ("font-size", "18"),
        ("font-weight", "700"),
        ("font-style", "italic"),
    ] {
        assert_eq!(
            wrapper.attributes.get(attribute).map(String::as_str),
            Some(expected)
        );
    }
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn embedded_svg_layout_uses_inherited_and_explicit_faces() -> TestResult {
    let mut style = crate::renderer::backends::html_interactive::style::CssStyle::browser_default();
    style.font_family = "Helvetica".to_string();
    style.font_size = 18.0;
    style.font_weight = 700;
    style.italic = true;
    let markup = r#"<svg xmlns="http://www.w3.org/2000/svg" width="160" height="48"><text id="parent" x="4" y="24">Parent</text><text id="child" x="4" y="44" font-family="Times New Roman" font-size="12" font-weight="400" font-style="normal">Child</text></svg>"#;
    let wrapped = inherit_svg_text_style(markup, &style);
    let document = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="160" height="48">{wrapped}</svg>"#
    );
    let database = system_font_database();
    let options = resvg::usvg::Options {
        fontdb: std::sync::Arc::new(database),
        ..resvg::usvg::Options::default()
    };
    let tree =
        resvg::usvg::Tree::from_str(&document, &options).map_err(|error| error.to_string())?;
    let parent = positioned_face(tree.node_by_id("parent"), &tree)?;
    let child = positioned_face(tree.node_by_id("child"), &tree)?;
    assert_eq!(parent.font_size, 18.0);
    assert_eq!(parent.weight, 700);
    assert_eq!(parent.style, resvg::usvg::FontStyle::Italic);
    assert_eq!(child.font_size, 12.0);
    assert_eq!(child.weight, 400);
    assert_eq!(child.style, resvg::usvg::FontStyle::Normal);
    assert_ne!(parent.post_script_name, child.post_script_name);
    Ok(())
}

#[cfg(target_os = "macos")]
fn system_font_database() -> resvg::usvg::fontdb::Database {
    let mut database = resvg::usvg::fontdb::Database::new();
    database.load_system_fonts();
    database
}

#[cfg(target_os = "macos")]
struct PositionedFace {
    post_script_name: String,
    font_size: f32,
    weight: u16,
    style: resvg::usvg::FontStyle,
}

#[cfg(target_os = "macos")]
fn positioned_face(
    node: Option<&resvg::usvg::Node>,
    tree: &resvg::usvg::Tree,
) -> TestResult<PositionedFace> {
    let Some(resvg::usvg::Node::Text(text)) = node else {
        return Err("expected text node".to_string());
    };
    let glyph = text
        .layouted()
        .iter()
        .flat_map(|span| span.positioned_glyphs.iter())
        .next()
        .ok_or("expected positioned glyph")?;
    let face = tree
        .fontdb()
        .face(glyph.font)
        .ok_or("expected selected font face")?;
    Ok(PositionedFace {
        post_script_name: face.post_script_name.clone(),
        font_size: glyph.font_size(),
        weight: face.weight.0,
        style: face.style.into(),
    })
}

#[path = "layout_media_svg_image_tests.rs"]
mod svg_image;
