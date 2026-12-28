use super::super::layout::HtmlLayoutRenderer;
use super::super::style::CssStyle;
use super::super::types::{DetailsContext, LayoutContext};
use super::Display;
use super::partition::partition_flow_items;
use crate::renderer::backends::html_browser::HtmlBrowserViewport;
use crate::renderer::backends::html_document::HtmlDocumentNode;
use std::collections::HashMap;

#[test]
fn none_and_empty_flow_paths_preserve_the_current_position() {
    let viewport = HtmlBrowserViewport {
        width: 320,
        height: 240,
        device_scale_factor: 1.0,
    };
    let mut renderer = HtmlLayoutRenderer::new(viewport, 0.0, &HashMap::new(), None);
    let mut style = CssStyle::browser_default();
    style.display = Display::None;
    assert_empty_flow_position(&mut renderer, &style, 7.0);

    style.display = Display::FlowRoot;
    assert_empty_flow_position(&mut renderer, &style, 8.0);

    style.display = Display::Flex;
    let whitespace = [HtmlDocumentNode::Text(" \n ".to_string())];
    assert_eq!(
        renderer.render_flow_children(
            &whitespace,
            LayoutContext::new(0.0, 9.0, 100.0, &style, DetailsContext::NONE),
            None,
        ),
        Ok(9.0)
    );
}

#[test]
fn positioned_list_items_keep_their_source_order_marker() {
    let children = [
        HtmlDocumentNode::Element {
            node_id: 1,
            tag: "li".to_string(),
            attributes: vec![("style".to_string(), "position:absolute".to_string())],
            children: Vec::new(),
        },
        HtmlDocumentNode::Element {
            node_id: 2,
            tag: "li".to_string(),
            attributes: Vec::new(),
            children: Vec::new(),
        },
    ];
    let items = partition_flow_items(&children, &CssStyle::browser_default(), Some(true));

    assert_eq!(items.positioned.len(), 1);
    assert_eq!(items.in_flow.len(), 1);
    assert_eq!(
        items.positioned[0].marker.map(|marker| marker.ordered),
        Some(true)
    );
    assert_eq!(
        items.positioned[0].marker.map(|marker| marker.index),
        Some(1)
    );
    assert_eq!(items.in_flow[0].marker.map(|marker| marker.index), Some(2));
}

fn assert_empty_flow_position(renderer: &mut HtmlLayoutRenderer, style: &CssStyle, y: f32) {
    assert_eq!(
        renderer.render_flow_children(
            &[],
            LayoutContext::new(0.0, y, 100.0, style, DetailsContext::NONE),
            None,
        ),
        Ok(y)
    );
}
