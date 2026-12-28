use super::*;

#[test]
fn high_density_pointer_coordinates_hit_logical_css_targets() -> TestResult {
    let source = HtmlBrowserSource::new(
        r#"<button id=run style="margin-left:100px" onclick="this.textContent='Clicked'">Run</button>"#,
        "https://example.test/docs/index.html",
    )
    .map_err(to_string)?;
    let viewport = HtmlBrowserViewport::new(640, 480, 2.0).map_err(to_string)?;
    let mut session =
        super::super::super::HtmlInteractiveSession::start(source, viewport).map_err(to_string)?;

    for input in [
        HtmlBrowserInput::PointerDown {
            x: 234.0,
            y: 34.0,
            button: 0,
        },
        HtmlBrowserInput::PointerUp {
            x: 234.0,
            y: 34.0,
            button: 0,
        },
    ] {
        session.dispatch_input(input).map_err(to_string)?;
    }

    let snapshot = session.runtime.snapshot().map_err(to_string)?;
    assert!(snapshot.contains("Clicked"), "{snapshot}");
    Ok(())
}

pub(super) fn mismatch_target_coordinates(
    session: &super::super::super::HtmlInteractiveSession,
) -> TestResult<MismatchTargetCoordinates> {
    let target = session
        .hit_targets
        .first()
        .cloned()
        .ok_or_else(|| "input target must exist".to_string())?;
    let other_target = session
        .hit_targets
        .get(1)
        .cloned()
        .ok_or_else(|| "button target must exist".to_string())?;
    Ok(((target.x, target.y), (other_target.x, other_target.y)))
}
