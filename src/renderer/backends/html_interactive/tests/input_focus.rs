use super::super::super::html_browser::HtmlBrowserInput;
use super::support::{TestResult, click_element, start};

const TAB: &str = "Tab";
const SHIFT: &str = "Shift";

#[test]
fn focus_visible_outline_longhands_keep_focus_ring_and_explicit_none() -> TestResult {
    for (declaration, expected) in [
        (
            "outline-color:red",
            Some("stroke=\"red\" stroke-width=\"3\""),
        ),
        (
            "outline-width:5px",
            Some("stroke=\"#0969da\" stroke-width=\"5\""),
        ),
        (
            "outline:2px dashed #2878c8",
            Some("stroke-width=\"2\" stroke-dasharray=\"6 6\""),
        ),
        (
            "outline:2px dotted #2878c8",
            Some("stroke-width=\"2\" stroke-dasharray=\"2 2\""),
        ),
        ("outline-style:none", None),
        ("outline:none", None),
    ] {
        assert_focus_outline(declaration, expected)?;
    }
    Ok(())
}

fn assert_focus_outline(declaration: &str, expected: Option<&str>) -> TestResult {
    let html = format!("<style>input:focus-visible{{{declaration}}}</style><input id=target>");
    let mut session = start(&html)?;
    let before = session.layout().map_err(|error| error.to_string())?.svg;
    assert!(!before.contains("#0969da"));
    press_key(&mut session, TAB)?;
    let after = session.layout().map_err(|error| error.to_string())?.svg;
    if let Some(expected) = expected {
        assert!(after.contains(expected), "{after}");
    } else {
        assert!(!after.contains("#0969da"), "{after}");
        assert!(!after.contains("stroke=\"red\""), "{after}");
    }
    Ok(())
}

#[test]
fn focus_visible_author_outline_keeps_native_frame_and_geometry() -> TestResult {
    let mut session =
        start("<style>input:focus-visible{outline:3px solid #2878c8}</style><input id=target>")?;
    let before = super::support::element_box(&mut session, "target")?;
    let before_svg = session.layout().map_err(|error| error.to_string())?.svg;
    assert!(!before_svg.contains("#2878c8"));
    press_key(&mut session, TAB)?;
    let after = super::support::element_box(&mut session, "target")?;
    let svg = session.layout().map_err(|error| error.to_string())?.svg;
    assert!(
        svg.contains("stroke=\"#2878c8\" stroke-width=\"3\""),
        "{svg}"
    );
    assert!(svg.contains("fill=\"#767676\""), "{svg}");
    assert_eq!(
        (before.x, before.y, before.width, before.height),
        (after.x, after.y, after.width, after.height)
    );
    Ok(())
}

#[test]
fn pointer_to_keyboard_refocus_renders_visible_focus_for_each_control() -> TestResult {
    for markup in [
        "<button id=target>Focus</button>",
        "<a id=target href='#target'>Focus</a>",
    ] {
        assert_refocus_visibility(markup)?;
    }
    Ok(())
}

fn assert_refocus_visibility(markup: &str) -> TestResult {
    let html = format!(
        "{markup}<p id=events></p><script>const target = document.getElementById('target'); const events = document.getElementById('events'); for (const type of ['focus','blur']) target.addEventListener(type, () => events.textContent += type + '|');</script>"
    );
    let mut session = start(&html)?;
    let node = element_id(&mut session, "target")?;
    click_element(&mut session, "target")?;
    assert_eq!(session.focused_node, Some(node));
    assert!(!session.keyboard_modality && !session.focus_visible);
    let generation = session.generation;
    press_key(&mut session, TAB)?;
    assert_eq!(session.focused_node, Some(node));
    assert!(session.keyboard_modality && session.focus_visible);
    assert_eq!(session.generation, generation + 1);
    let snapshot = session
        .runtime
        .snapshot()
        .map_err(|error| error.to_string())?;
    assert!(snapshot.contains(">focus|</p>"), "{snapshot}");
    Ok(())
}

#[path = "input_focus_tab_order.rs"]
mod tab_order;
use tab_order::{element_id, press_key};
