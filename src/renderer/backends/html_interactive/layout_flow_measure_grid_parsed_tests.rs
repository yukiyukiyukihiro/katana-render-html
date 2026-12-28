const GRID_WIDTH: f32 = 80.0;

use super::*;

fn parsed_grid_width(markup: &str) -> Result<(f32, Option<taffy::style::AlignItems>), String> {
    let document = HtmlDocument::parse(markup);
    let nodes = document.interactive_nodes_with_styles(&HashMap::new());
    let grid = nodes
        .iter()
        .find_map(|node| find_tag(node, "section"))
        .ok_or("parsed grid section missing")?;
    let child = find_tag(grid, "p").ok_or("parsed grid item missing")?;
    let parent_style = item_style(grid, &CssStyle::browser_default(), GRID_WIDTH, 1);
    let child_style = item_style(child, &parent_style, GRID_WIDTH, 1);
    let width = measured_widths(&[child], &[child_style], GRID_WIDTH, &parent_style)
        .first()
        .copied()
        .ok_or("parsed grid item width missing")?;
    Ok((width, parent_style.align_items))
}

#[test]
fn parsed_grid_normal_matches_omission_for_fixed_and_auto_tracks() -> Result<(), String> {
    for track in ["80px", "auto"] {
        let omitted = parsed_grid_width(&format!(
            "<section style='display:grid;grid-template-columns:{track};width:80px'><p>an intrinsic grid item</p></section>"
        ))?;
        let normal = parsed_grid_width(&format!(
            "<section style='display:grid;grid-template-columns:{track};align-items:normal;width:80px'><p>an intrinsic grid item</p></section>"
        ))?;

        assert_eq!(omitted.1, None);
        assert_eq!(normal.1, Some(taffy::style::AlignItems::NORMAL));
        assert_eq!(normal.0, omitted.0, "track={track}");
    }
    Ok(())
}

#[test]
fn parsed_grid_measurement_rejects_missing_section_and_item() {
    for (html, expected) in [
        ("<main><p>item</p></main>", "parsed grid section missing"),
        (
            "<section style='display:grid'><div>item</div></section>",
            "parsed grid item missing",
        ),
    ] {
        assert_eq!(parsed_grid_width(html).err().as_deref(), Some(expected));
    }
}

#[test]
fn grid_measurements_preserve_fixed_intrinsic_and_fraction_tracks() {
    let first = HtmlDocumentNode::Text("Menu".to_string());
    let second = HtmlDocumentNode::Text("Content".to_string());
    let style = CssStyle::browser_default();
    let items = [&first, &second];
    let styles = [style.clone(), style.clone()];

    let mut fixed = style.clone();
    fixed.display = Display::Grid;
    fixed.grid_template_columns = vec![CssGridTrack::Length(100.0), CssGridTrack::Fraction(1.0)];
    fixed.gap = 12.0;
    assert_eq!(
        measured_widths(&items, &styles, 280.0, &fixed),
        [100.0, 168.0]
    );

    fixed.grid_template_columns = vec![CssGridTrack::MaxContent, CssGridTrack::Fraction(1.0)];
    let measured = measured_widths(&items, &styles, 280.0, &fixed);
    assert!(measured[0] < measured[1]);
}

#[test]
fn grid_measurements_respect_minmax_minimums_and_fraction_growth() {
    let first = HtmlDocumentNode::Text("First".to_string());
    let second = HtmlDocumentNode::Text("Second".to_string());
    let style = CssStyle::browser_default();
    let items = [&first, &second];
    let styles = [style.clone(), style.clone()];
    let mut grid = style;
    grid.display = Display::Grid;
    grid.gap = 10.0;
    grid.grid_template_columns = vec![
        CssGridTrack::MinMax {
            min: CssGridTrackBreadth::Length(80.0),
            max: CssGridTrackBreadth::Fraction(1.0),
        },
        CssGridTrack::MinMax {
            min: CssGridTrackBreadth::Length(120.0),
            max: CssGridTrackBreadth::Fraction(1.0),
        },
    ];

    assert_eq!(
        measured_widths(&items, &styles, 310.0, &grid),
        [150.0, 150.0]
    );
}

#[test]
fn grid_measurements_cover_percent_min_content_auto_and_empty_tracks() {
    let first = HtmlDocumentNode::Text("long word".to_string());
    let second = HtmlDocumentNode::Text("content".to_string());
    let style = CssStyle::browser_default();
    let items = [&first, &second];
    let styles = [style.clone(), style.clone()];
    let mut grid = style;
    grid.display = Display::Grid;
    grid.grid_template_columns = vec![CssGridTrack::Percent(0.25), CssGridTrack::MinContent];
    let intrinsic = measured_widths(&items, &styles, 200.0, &grid);
    assert_eq!(intrinsic[0], 50.0);
    assert!(intrinsic[1] > 40.0);

    grid.grid_template_columns = vec![CssGridTrack::Length(50.0), CssGridTrack::Auto];
    assert_eq!(
        measured_widths(&items, &styles, 200.0, &grid),
        [50.0, 150.0]
    );
    grid.grid_template_columns = vec![CssGridTrack::Length(50.0)];
    assert_eq!(
        measured_widths(&items[..1], &styles[..1], 200.0, &grid),
        [50.0]
    );
    grid.grid_template_columns.clear();
    assert_eq!(
        measured_widths(&items[..1], &styles[..1], 200.0, &grid),
        [200.0]
    );
}
