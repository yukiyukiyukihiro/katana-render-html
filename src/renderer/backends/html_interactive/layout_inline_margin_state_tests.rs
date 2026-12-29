use super::{BlockMargins, CssStyle, MarginCollapseState, block_margins_for_style};

#[test]
fn mixed_margin_chain_keeps_both_extrema_until_next_nonempty_block() {
    let mut state = MarginCollapseState::default();
    state.remember(BlockMargins {
        top: 0.0,
        bottom: 10.0,
        collapses_through: false,
    });
    let empty = BlockMargins {
        top: -5.0,
        bottom: 7.0,
        collapses_through: true,
    };
    assert_eq!(state.overlap(empty), 7.0);
    state.remember(empty);
    assert_eq!(state.bottom(), 5.0);
    let next = BlockMargins {
        top: 9.0,
        bottom: 0.0,
        collapses_through: false,
    };
    assert_eq!(state.overlap(next), 9.0);
}

#[test]
fn block_margin_candidates_depend_on_display_and_normal_flow() {
    for (declarations, expected) in [
        ("display:flow-root;margin:4px 0", Some(4.0)),
        ("display:grid;margin:4px 0", Some(4.0)),
        ("display:inline-flex;margin:4px 0", None),
        ("display:none;margin:4px 0", None),
        ("position:absolute;margin:4px 0", None),
        ("float:left;margin:4px 0", None),
    ] {
        let style = CssStyle::from_attributes(
            &[("style".into(), declarations.into())],
            &CssStyle::browser_default(),
        );
        let margins = block_margins_for_style(&[], &style, 220.0);
        assert_eq!(
            margins.map(|margin| margin.bottom),
            expected,
            "{declarations}"
        );
    }
}
