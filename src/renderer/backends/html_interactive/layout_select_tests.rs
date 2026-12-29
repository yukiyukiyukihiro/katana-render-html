use super::super::HtmlInteractiveSession;
use super::super::tests::test_error;
use super::{SELECT_HEIGHT, option_texts, select_text_inset, selected_option_text};
use crate::renderer::backends::html_browser::{HtmlBrowserSource, HtmlBrowserViewport};
use crate::renderer::backends::html_document::HtmlDocumentNode;
use crate::renderer::backends::html_interactive::style::CssStyle;

const NESTED_CONTAINER_NODE_ID: u64 = 1;
const NESTED_OPTION_NODE_ID: u64 = 2;
const SELECT_VIEWPORT_WIDTH: u32 = 320;
const SELECT_VIEWPORT_HEIGHT: u32 = 120;
const DEVICE_SCALE: f32 = 1.0;
const EXPLICIT_SELECT_WIDTH: f32 = 180.0;
const EXPLICIT_SELECT_HEIGHT: f32 = 44.0;
const EMPTY_SELECT_WIDTH: f32 = 80.0;
const SCROLL_X: f32 = 19.0;
const SCROLL_Y: f32 = 12.0;
const NATIVE_SELECT_TEXT_INSET: f32 = 4.0;
const AUTHOR_PADDING: f32 = 10.0;

#[test]
fn option_texts_walks_nested_elements_and_selected_option() {
    let options = vec![HtmlDocumentNode::Element {
        tag: "div".to_string(),
        attributes: Vec::new(),
        children: vec![HtmlDocumentNode::Element {
            node_id: NESTED_OPTION_NODE_ID,
            tag: "option".to_string(),
            attributes: vec![("selected".to_string(), String::new())],
            children: vec![HtmlDocumentNode::Text("Nested choice".to_string())],
        }],
        node_id: NESTED_CONTAINER_NODE_ID,
    }];

    let choices = option_texts(&options);
    assert_eq!(choices, vec![("Nested choice".to_string(), true)]);
    assert_eq!(selected_option_text(&choices), "Nested choice");
}

#[test]
fn selected_option_falls_back_to_first_and_empty() {
    let choices = vec![("First".to_string(), false), ("Second".to_string(), false)];
    assert_eq!(selected_option_text(&choices), "First");
    assert_eq!(selected_option_text(&[]), "");
}

#[test]
fn native_select_text_inset_tracks_the_left_padding_edge_and_appearance() {
    let native = CssStyle::browser_default();
    assert_eq!(select_text_inset(&native, true), NATIVE_SELECT_TEXT_INSET);

    let vertical_padding = parsed_select_style("padding-top:10px;padding-bottom:10px");
    assert!(vertical_padding.explicit_padding);
    assert!(!vertical_padding.explicit_padding_left);
    assert_eq!(
        select_text_inset(&vertical_padding, true),
        NATIVE_SELECT_TEXT_INSET
    );

    let left_padding = parsed_select_style("padding-left:10px");
    assert!(left_padding.explicit_padding_left);
    assert_eq!(select_text_inset(&left_padding, true), 0.0);
    let shorthand_padding = parsed_select_style("padding:10px");
    assert!(shorthand_padding.explicit_padding_left);
    assert_eq!(select_text_inset(&shorthand_padding, true), 0.0);
    assert_eq!(select_text_inset(&native, false), 0.0);
}

#[test]
fn native_select_auto_width_uses_only_horizontal_padding() -> Result<(), String> {
    /* Chrome: long option is default/top=199, left=209, shorthand=219. */
    let mut session = long_option_padding_session()?;
    session.layout().map_err(test_error)?;
    let default = select_dimensions(&mut session, "default")?;
    let vertical = select_dimensions(&mut session, "vertical")?;
    let left = select_dimensions(&mut session, "left")?;
    let shorthand = select_dimensions(&mut session, "shorthand")?;

    assert_eq!(vertical.0, default.0);
    assert_eq!(vertical.1, default.1 + AUTHOR_PADDING * 2.0);
    assert_eq!(left.0, default.0 + AUTHOR_PADDING);
    assert_eq!(shorthand.0, default.0 + AUTHOR_PADDING * 2.0);
    assert_eq!(shorthand.1, default.1 + AUTHOR_PADDING * 2.0);
    Ok(())
}

fn long_option_padding_session() -> Result<HtmlInteractiveSession, String> {
    let source = HtmlBrowserSource::new(
        r#"<style>html,body{margin:0}select{display:block}</style>
<select id=default><option selected>long-option-value-0123456789</option></select>
<select id=vertical style="padding-top:10px;padding-bottom:10px"><option selected>long-option-value-0123456789</option></select>
<select id=left style="padding-left:10px"><option selected>long-option-value-0123456789</option></select>
<select id=shorthand style="padding:10px"><option selected>long-option-value-0123456789</option></select>"#,
        "https://example.test/select-padding.html",
    )
    .map_err(test_error)?;
    let viewport =
        HtmlBrowserViewport::new(SELECT_VIEWPORT_WIDTH, SELECT_VIEWPORT_HEIGHT, DEVICE_SCALE)
            .map_err(test_error)?;
    HtmlInteractiveSession::start(source, viewport).map_err(test_error)
}

fn parsed_select_style(declaration: &str) -> CssStyle {
    let inherited = CssStyle::browser_default();
    CssStyle::from_element(
        "select",
        &[("style".to_string(), declaration.to_string())],
        &inherited,
    )
}

#[path = "layout_select_parsed_hit_tests.rs"]
mod parsed_hit;
use parsed_hit::select_dimensions;
