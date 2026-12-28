use crate::renderer::backends::html_browser::{HtmlBrowserSource, HtmlBrowserViewport};
use crate::renderer::backends::html_interactive::HtmlInteractiveSession;
use crate::renderer::backends::html_interactive::tests::support::element_box;

const VIEWPORT_WIDTH: u32 = 320;
const VIEWPORT_HEIGHT: u32 = 240;
const RESIZED_VIEWPORT_WIDTH: u32 = 400;
const FLOAT_HEIGHT: f32 = 40.0;
const EXPLICIT_HEIGHT: f32 = 20.0;
const INITIAL_PERCENT_WIDTH: f32 = 160.0;
const RESIZED_PERCENT_WIDTH: f32 = 200.0;
const POSITION_EPSILON: f32 = 0.01;

const BFC_FLOAT_HEIGHT_DOCUMENT: &str = r#"<style>
html, body { margin: 0; }
.subject { width: 100px; }
.child { float: left; width: 20px; height: 40px; }
#overflow-parent { overflow: hidden; }
#inline-wrapper { font-size: 0; line-height: 0; }
#inline-parent { display: inline-block; }
#float-parent { float: left; }
.after { clear: both; height: 1px; }
</style><div id=overflow-parent class=subject><div class=child></div></div>
<div id=overflow-after class=after></div>
<div id=inline-wrapper><span id=inline-parent class=subject><span class=child></span></span></div>
<div id=inline-after class=after></div>
<div id=float-parent class=subject><div class=child></div></div>
<div id=float-after class=after></div>"#;

const POSITIONED_FLOAT_HEIGHT_DOCUMENT: &str = r#"<style>
html, body { margin: 0; }
.parent { left: 0; width: 100px; }
#absolute-parent { position: absolute; top: 0; }
#fixed-parent { position: fixed; top: 60px; }
.child { float: left; width: 20px; height: 40px; }
</style><div id=absolute-parent class=parent><div id=absolute-child class=child></div></div>
<div id=fixed-parent class=parent><div id=fixed-child class=child></div></div>"#;

#[test]
fn overflow_hidden_auto_height_contains_float() -> Result<(), String> {
    let mut session = start(BFC_FLOAT_HEIGHT_DOCUMENT)?;
    assert_containing_geometry(
        &mut session,
        "overflow-parent",
        "overflow-after",
        0.0,
        FLOAT_HEIGHT,
    )?;
    Ok(())
}

#[test]
fn inline_block_auto_height_contains_float() -> Result<(), String> {
    let mut session = start(BFC_FLOAT_HEIGHT_DOCUMENT)?;
    assert_containing_geometry(
        &mut session,
        "inline-parent",
        "inline-after",
        41.0,
        FLOAT_HEIGHT,
    )?;
    Ok(())
}

#[test]
fn float_auto_height_contains_nested_float() -> Result<(), String> {
    let mut session = start(BFC_FLOAT_HEIGHT_DOCUMENT)?;
    assert_containing_geometry(
        &mut session,
        "float-parent",
        "float-after",
        82.0,
        FLOAT_HEIGHT,
    )?;
    Ok(())
}

#[test]
fn absolute_and_fixed_auto_heights_contain_float_only_children() -> Result<(), String> {
    let mut session = start(POSITIONED_FLOAT_HEIGHT_DOCUMENT)?;

    /* WHY: Chrome makes positioned elements BFCs, so their auto height contains floated children. */
    let results = [
        assert_positioned_geometry(&mut session, "absolute-parent", "absolute-child", 0.0),
        assert_positioned_geometry(&mut session, "fixed-parent", "fixed-child", 60.0),
    ];
    let failures = results
        .into_iter()
        .filter_map(Result::err)
        .collect::<Vec<_>>();
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("; "))
    }
}

#[path = "layout_bfc_float_height_geometry_overflow_tests.rs"]
mod geometry_overflow;
use geometry_overflow::{assert_containing_geometry, assert_positioned_geometry, start};
