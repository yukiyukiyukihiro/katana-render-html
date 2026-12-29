use super::*;

fn find_class<'a>(nodes: &'a [HtmlDocumentNode], class_name: &str) -> Option<&'a HtmlDocumentNode> {
    nodes.iter().find_map(|node| match node {
        HtmlDocumentNode::Element {
            attributes,
            children,
            ..
        } => {
            if attributes
                .iter()
                .any(|(name, value)| name == "class" && value == class_name)
            {
                Some(node)
            } else {
                find_class(children, class_name)
            }
        }
        HtmlDocumentNode::Text(_) => None,
    })
}

pub(super) fn probe_parts(html: &str) -> Result<(CssStyle, Vec<HtmlDocumentNode>), String> {
    let document = HtmlDocument::parse(html);
    let nodes = document.interactive_nodes_with_styles(&HashMap::new());
    let probe = find_class(&nodes, "probe").ok_or("probe projection missing")?;
    let HtmlDocumentNode::Element {
        tag,
        attributes,
        children,
        ..
    } = probe
    else {
        return Err("probe projection was text".to_string());
    };
    Ok((
        CssStyle::from_element(tag, attributes, &CssStyle::browser_default()),
        children.clone(),
    ))
}

pub(super) fn render_probe(
    children: &[HtmlDocumentNode],
    style: &CssStyle,
    width: f32,
) -> (HtmlLayoutRenderer, f32) {
    let mut renderer = HtmlLayoutRenderer::new(
        HtmlBrowserViewport {
            width: width.ceil() as u32,
            height: VIEWPORT_HEIGHT,
            device_scale_factor: 1.0,
        },
        0.0,
        &HashMap::new(),
        None,
    );
    let bottom = renderer.render_nodes(children, 0.0, 0.0, width, style, DetailsContext::NONE);
    (renderer, bottom)
}

pub(super) fn svg_text_element<'a>(svg: &'a str, text: &str) -> Result<&'a str, String> {
    let end = svg
        .find(&format!(">{text}<"))
        .ok_or_else(|| format!("{text} text missing"))?;
    let start = svg[..end]
        .rfind("<text ")
        .ok_or_else(|| format!("{text} text element missing"))?;
    Ok(&svg[start..end])
}

pub(super) fn svg_attribute(element: &str, name: &str) -> Result<f32, String> {
    element
        .split(&format!("{name}=\""))
        .nth(1)
        .and_then(|value| value.split('"').next())
        .ok_or_else(|| format!("{name} missing"))?
        .parse::<f32>()
        .map_err(|error| format!("{name} parse failed: {error}"))
}

#[test]
fn parsed_empty_boundaries_keep_renderer_and_planner_in_sync() -> Result<(), String> {
    let html = "<div class=probe style=\"font-size:16px;line-height:24px\">prefix<span></span> <span></span> <span></span> next</div>";
    let (style, children) = probe_parts(html)?;
    let text_width = super::super::super::super::InlineMeasurement::text_width;
    let width =
        text_width("prefix", &style) + text_width("next", &style) + text_width(" ", &style) * 1.5;
    let plan = InlineLinePlan::for_run(&children, &style, &HashSet::new(), width);
    assert!(
        plan.advance(0, 2).is_none(),
        "collapsed spaces must fit one line"
    );
    let (renderer, bottom) = render_probe(&children, &style, width);
    let planned = plan.advance(0, 1).ok_or("planned line missing")?;
    assert!((bottom - planned).abs() <= 1.0 / 64.0);
    let next_x = svg_attribute(svg_text_element(&renderer.svg, "next")?, "x")?;
    let expected = text_width("prefix", &style) + text_width(" ", &style);
    assert!((next_x - expected).abs() <= 1.0 / 64.0);
    Ok(())
}

#[test]
fn parsed_atomic_after_empty_boundaries_starts_on_the_wrapped_line() -> Result<(), String> {
    let html = "<div class=probe style=\"font-size:16px;line-height:24px\">AB<span></span> <span></span><span style=\"display:inline-flex;width:20px;height:24px\">AV</span></div>";
    let (style, children) = probe_parts(html)?;
    let atomic = children.iter().find(|node| matches!(node, HtmlDocumentNode::Element { attributes, .. } if attributes.iter().any(|(_, value)| value.contains("inline-flex")))).ok_or("atomic projection missing")?;
    let atomic_id = match atomic {
        HtmlDocumentNode::Element { node_id, .. } => *node_id,
        HtmlDocumentNode::Text(_) => return Err("atomic projection was text".to_string()),
    };
    let measure = super::super::super::super::InlineMeasurement::text_width;
    let atomic_width =
        super::super::super::super::InlineMeasurement::node_width(atomic, &style, 200.0)
            .ok_or("atomic width missing")?;
    let width = measure("AB", &style) + atomic_width + measure(" ", &style) * 0.5;
    let (renderer, bottom) = render_probe(&children, &style, width);
    let plan = InlineLinePlan::for_run(&children, &style, &HashSet::new(), width);
    let planned = plan.advance(0, 2).ok_or("atomic wrap was not planned")?;
    assert!((bottom - planned).abs() <= 1.0 / 64.0);
    let atomic_box = renderer
        .element_boxes
        .iter()
        .find(|element| element.node_id == atomic_id)
        .ok_or("atomic box missing")?;
    assert_eq!(atomic_box.x, 0.0);
    assert!(atomic_box.y >= style.line_height);
    Ok(())
}

#[test]
fn parsed_break_drops_pending_space_before_next_line() -> Result<(), String> {
    let (style, children) = probe_parts("<div class=probe>prefix <br>next</div>")?;
    let (renderer, _) = render_probe(&children, &style, VIEWPORT_WIDTH as f32);
    let next = svg_text_element(&renderer.svg, "next")?;
    assert_eq!(svg_attribute(next, "x")?, 0.0);
    assert!(svg_attribute(next, "y")? > 0.0);
    Ok(())
}
