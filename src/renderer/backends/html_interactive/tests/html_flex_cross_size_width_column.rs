use super::*;

#[test]
fn explicit_cross_width_overflows_flex_column_without_stretch() -> Result<(), String> {
    let (child, parent_style, child_style) = projected_flex_pair(
        "<section style=\"display:flex;flex-direction:column;align-items:flex-start;width:100px;background:#123456\"><div style=\"width:200px;height:20px;background:#dc2626\">fixed</div></section>",
    )?;

    assert_eq!(parent_style.background.as_deref(), Some("#123456"));
    assert_eq!(child_style.background.as_deref(), Some("#dc2626"));
    assert_eq!(child_style.width, Some(CssLength::Px(200.0)));
    assert_eq!(
        measured_widths(&[&child], &[child_style], CONTAINER_WIDTH, &parent_style),
        [EXPLICIT_CHILD_WIDTH]
    );
    Ok(())
}

#[test]
fn explicit_cross_width_is_preserved_when_column_stretches() -> Result<(), String> {
    let (child, parent_style, child_style) = projected_flex_pair(
        "<section style=\"display:flex;flex-direction:column;align-items:stretch;width:100px;background:#123456\"><div style=\"width:200px;height:20px;background:#dc2626\">fixed</div></section>",
    )?;

    assert_eq!(
        measured_widths(&[&child], &[child_style], CONTAINER_WIDTH, &parent_style),
        [EXPLICIT_CHILD_WIDTH]
    );
    Ok(())
}

#[test]
fn intrinsic_cross_width_still_shrinks_to_the_flex_container() -> Result<(), String> {
    let (child, parent_style, child_style) = projected_flex_pair(
        "<section style=\"display:flex;flex-direction:column;align-items:flex-start;width:100px;background:#123456\"><div style=\"height:20px;background:#dc2626\">an intrinsic item wider than its container</div></section>",
    )?;

    let measured = measured_widths(&[&child], &[child_style], CONTAINER_WIDTH, &parent_style)[0];
    assert_eq!(measured, CONTAINER_WIDTH);
    Ok(())
}

#[test]
fn omitted_align_items_matches_stretch_for_intrinsic_column_item() -> Result<(), String> {
    let markups = [
        "<section style=\"display:flex;flex-direction:column;width:100px\"><div style=\"height:20px;background:#dc2626\">an intrinsic item wider than its container</div></section>",
        "<section style=\"display:flex;flex-direction:column;align-items:stretch;width:100px\"><div style=\"height:20px;background:#dc2626\">an intrinsic item wider than its container</div></section>",
        "<section style=\"display:flex;flex-direction:column;align-items:normal;width:100px\"><div style=\"height:20px;background:#dc2626\">an intrinsic item wider than its container</div></section>",
        "<section style=\"display:flex;flex-direction:column;align-items:flex-start;width:100px\"><div style=\"height:20px;background:#dc2626\">an intrinsic item wider than its container</div></section>",
    ];
    let widths = markups
        .into_iter()
        .map(|markup| {
            let (child, parent, child_style) = projected_flex_pair(markup)?;
            Ok(measured_widths(&[&child], &[child_style], CONTAINER_WIDTH, &parent)[0])
        })
        .collect::<Result<Vec<_>, String>>()?;
    assert_eq!(widths[0], widths[1]);
    assert_eq!(widths[0], widths[2]);
    assert_eq!(widths[3], CONTAINER_WIDTH);
    assert_eq!(widths[0], CONTAINER_WIDTH);
    let svgs = markups
        .into_iter()
        .map(rendered_flex_svg)
        .collect::<Result<Vec<_>, String>>()?;
    assert_eq!(svgs[0], svgs[1]);
    assert_eq!(svgs[0], svgs[2]);
    assert_eq!(svgs[0], svgs[3]);
    assert!(svgs[0].contains(r##"<rect x="8" y="8" width="100" height="20" fill="#dc2626"/>"##));

    assert_intrinsic_reverse_column_width()?;
    Ok(())
}

fn assert_intrinsic_reverse_column_width() -> Result<(), String> {
    let reverse_omitted = projected_flex_pair(
        "<section style=\"display:flex;flex-direction:column-reverse;width:100px\"><div style=\"height:20px;background:#dc2626\">an intrinsic item wider than its container</div></section>",
    )?;
    let reverse_normal = projected_flex_pair(
        "<section style=\"display:flex;flex-direction:column-reverse;align-items:normal;width:100px\"><div style=\"height:20px;background:#dc2626\">an intrinsic item wider than its container</div></section>",
    )?;
    let reverse_omitted_width = measured_widths(
        &[&reverse_omitted.0],
        &[reverse_omitted.2],
        CONTAINER_WIDTH,
        &reverse_omitted.1,
    )[0];
    let reverse_normal_width = measured_widths(
        &[&reverse_normal.0],
        &[reverse_normal.2],
        CONTAINER_WIDTH,
        &reverse_normal.1,
    )[0];
    assert_eq!(reverse_normal_width, reverse_omitted_width);
    assert_eq!(reverse_normal_width, CONTAINER_WIDTH);
    Ok(())
}

#[test]
fn explicit_cross_width_respects_min_and_max_constraints() -> Result<(), String> {
    let (child, parent, min_style) = projected_flex_pair(
        "<section style=\"display:flex;flex-direction:column;align-items:flex-start;width:100px\"><div style=\"width:80px;min-width:140px;height:20px\">min</div></section>",
    )?;
    assert_eq!(
        measured_widths(&[&child], &[min_style], CONTAINER_WIDTH, &parent),
        [140.0]
    );

    let (child, parent, max_style) = projected_flex_pair(
        "<section style=\"display:flex;flex-direction:column;align-items:flex-start;width:100px\"><div style=\"width:200px;max-width:120px;height:20px\">max</div></section>",
    )?;
    assert_eq!(
        measured_widths(&[&child], &[max_style], CONTAINER_WIDTH, &parent),
        [120.0]
    );
    Ok(())
}

pub(super) fn projected_flex_pair(
    markup: &str,
) -> Result<(HtmlDocumentNode, CssStyle, CssStyle), String> {
    let document = HtmlDocument::parse(markup);
    let nodes = document.interactive_nodes_with_styles(&HashMap::new());
    let parent = nodes
        .iter()
        .find_map(|node| find_tag(node, "section"))
        .ok_or("flex container projection missing")?;
    let child = find_tag(parent, "div").ok_or("flex child projection missing")?;
    let inherited = CssStyle::browser_default();
    let parent_style = item_style(parent, &inherited, CONTAINER_WIDTH, 1);
    let child_style = item_style(child, &parent_style, CONTAINER_WIDTH, 1);
    Ok((child.clone(), parent_style, child_style))
}

pub(super) fn rendered_flex_svg(markup: &str) -> Result<String, String> {
    let document = HtmlDocument::parse(markup);
    let nodes = document.interactive_nodes_with_styles(&HashMap::new());
    let viewport = HtmlBrowserViewport::new(320, 120, 1.0).map_err(|error| error.to_string())?;
    Ok(HtmlLayoutRenderer::render(&nodes, viewport, 0.0, &HashMap::new(), None)?.svg)
}
