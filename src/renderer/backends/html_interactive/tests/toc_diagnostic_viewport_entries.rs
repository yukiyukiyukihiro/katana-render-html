use super::*;

pub(super) fn probe_viewport(
    source: &HtmlBrowserSource,
    output: &Path,
    width: u32,
    height: u32,
    scale: f32,
) -> TestResult<Value> {
    let viewport = HtmlBrowserViewport::new(width, height, scale).map_err(to_string)?;
    let mut manifest_session =
        HtmlInteractiveSession::start(source.clone(), viewport).map_err(to_string)?;
    let entries = toc_entries(&mut manifest_session, width as f32)?;
    let captures = capture_entries(source, output, viewport, width, height, &entries)?;
    Ok(viewport_report(width, height, scale, captures))
}

fn viewport_report(width: u32, height: u32, scale: f32, entries: Vec<Value>) -> Value {
    json!({ "viewport": { "width": width, "height": height, "scale": scale }, "entries": entries })
}

pub(super) fn toc_entries(
    session: &mut HtmlInteractiveSession,
    width: f32,
) -> TestResult<Vec<TocEntry>> {
    let selectors = toc_selectors()?;
    let no_focused_nodes = HashSet::new();
    let nodes = session
        .runtime
        .interactive_nodes_at_width_with_focus(
            width,
            &session.hovered_nodes,
            &no_focused_nodes,
            &no_focused_nodes,
        )
        .map_err(to_string)?;
    let mut entries = Vec::new();
    for node in &nodes {
        collect_entries(
            node,
            &mut session.runtime,
            &selectors,
            &mut Vec::new(),
            &mut entries,
        );
    }
    Ok(entries)
}

fn toc_selectors() -> TestResult<[CssSelector; 2]> {
    let legacy = CssSelector::parse(".sidebar .toc-item[href^='#']")
        .ok_or_else(|| "invalid legacy TOC selector".to_string())?;
    let navigation = CssSelector::parse("nav a[href^='#']")
        .ok_or_else(|| "invalid navigation TOC selector".to_string())?;
    Ok([legacy, navigation])
}

fn collect_entries(
    node: &HtmlDocumentNode,
    runtime: &mut crate::renderer::backends::html_runtime::StaticHtmlRuntimeSession,
    selectors: &[CssSelector],
    ancestors: &mut Vec<CssAncestor>,
    entries: &mut Vec<TocEntry>,
) {
    let HtmlDocumentNode::Element {
        node_id,
        tag,
        attributes,
        children,
    } = node
    else {
        return;
    };
    if tag == "a" {
        collect_toc_anchor(*node_id, attributes, selectors, ancestors, runtime, entries);
    }
    ancestors.push(CssAncestor::new_at_state_with_type(
        tag, attributes, 1, 1, 1, false,
    ));
    for child in children {
        collect_entries(child, runtime, selectors, ancestors, entries);
    }
    ancestors.pop();
}

fn collect_toc_anchor(
    node_id: u64,
    attributes: &HtmlAttributes,
    selectors: &[CssSelector],
    ancestors: &[CssAncestor],
    runtime: &mut crate::renderer::backends::html_runtime::StaticHtmlRuntimeSession,
    entries: &mut Vec<TocEntry>,
) {
    let Some(href) = attributes
        .iter()
        .find(|(name, _)| name == "href")
        .map(|(_, value)| value)
        .filter(|value| value.starts_with('#'))
    else {
        return;
    };
    if !is_toc_anchor(attributes, selectors, ancestors) {
        return;
    }
    let hash = href[1..].to_owned();
    if let Some(target_node_id) = runtime.node_for_element_id(&hash).map(|id| id.0) {
        entries.push(TocEntry {
            node_id,
            target_node_id,
            hash,
        });
    }
}

fn is_toc_anchor(
    attributes: &HtmlAttributes,
    selectors: &[CssSelector],
    ancestors: &[CssAncestor],
) -> bool {
    selectors
        .iter()
        .any(|selector| selector.matches_at_with_type("a", attributes, ancestors, 1, 1, 1))
}

#[test]
fn collects_navigation_and_legacy_toc_links_once_in_document_order() -> TestResult {
    let source = HtmlBrowserSource::new(
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/html-harness/toc-selector-contract.html"
        )),
        "https://example.test/toc.html",
    )
    .map_err(to_string)?;
    let viewport = HtmlBrowserViewport::new(320, 240, 1.0).map_err(to_string)?;
    let mut session = HtmlInteractiveSession::start(source, viewport).map_err(to_string)?;
    let entries = toc_entries(&mut session, 320.0)?;
    let hashes = entries
        .iter()
        .map(|entry| entry.hash.as_str())
        .collect::<Vec<_>>();
    assert_eq!(hashes, ["legacy", "both", "nav"]);
    Ok(())
}
