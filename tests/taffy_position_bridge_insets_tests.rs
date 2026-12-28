use super::*;

#[test]
fn taffy_bridge_matches_chrome_for_percentage_constraints_and_margins()
-> Result<(), taffy::TaffyError> {
    let mut constrained = absolute_style();
    constrained.inset = Rect {
        left: length(20.0),
        right: length(30.0),
        top: auto(),
        bottom: auto(),
    };
    constrained.min_size = Size {
        width: percent(0.5),
        height: auto(),
    };
    constrained.max_size = Size {
        width: percent(0.8),
        height: auto(),
    };
    constrained.margin = Rect {
        left: auto(),
        right: auto(),
        top: length(0.0),
        bottom: length(0.0),
    };
    let constrained = layout_absolute_leaf(
        constrained,
        Size {
            width: 0.0,
            height: 20.0,
        },
    )?;
    // Chrome: min/maxの%は元の500px CB基準、残り50pxはauto marginへ等配分される。
    assert_positioned_box(constrained, 45.0, 400.0, 25.0, 25.0);

    Ok(())
}

#[test]
fn taffy_bridge_matches_chrome_for_percentage_edges() -> Result<(), taffy::TaffyError> {
    let mut percent_edges = absolute_style();
    percent_edges.inset = Rect {
        left: percent(0.1),
        right: percent(0.2),
        top: auto(),
        bottom: auto(),
    };
    percent_edges.min_size = Size {
        width: percent(0.5),
        height: auto(),
    };
    percent_edges.max_size = Size {
        width: percent(0.8),
        height: auto(),
    };
    percent_edges.margin = Rect {
        left: percent(0.1),
        right: percent(0.05),
        top: length(0.0),
        bottom: length(0.0),
    };
    let percent_edges = layout_absolute_leaf(
        percent_edges,
        Size {
            width: 0.0,
            height: 20.0,
        },
    )?;
    // Chrome: insetとmarginの%も500px CB基準で一度だけ解決される。
    assert_positioned_box(percent_edges, 100.0, 275.0, 50.0, 25.0);
    Ok(())
}
