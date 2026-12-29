use super::*;

#[test]
fn slide_deck_repaints_for_document_keys_fixed_controls_and_surface_clicks() -> TestResult {
    let mut session = start(SLIDE_DECK_DOCUMENT)?;
    let initial = session
        .latest_frame()
        .ok_or_else(|| "initial slide frame must exist".to_string())?;
    assert!(frame_contains_rgb(initial, [23, 51, 130]));
    assert!(!frame_contains_rgb(initial, [53, 168, 83]));
    assert_slide_state(&session, "1", "slide cover active", "slide")?;

    session
        .dispatch_input(HtmlBrowserInput::KeyDown {
            key: "ArrowRight".to_string(),
        })
        .map_err(to_string)?;
    let keyed = session
        .latest_frame()
        .ok_or_else(|| "keyboard slide frame must exist".to_string())?;
    assert!(frame_contains_rgb(keyed, [53, 168, 83]));
    assert_slide_state(&session, "2", "slide cover", "slide active")?;

    click_element(&mut session, "prev")?;
    assert_slide_state(&session, "1", "slide cover active", "slide")?;
    click_element(&mut session, "first")?;
    assert_slide_state(&session, "2", "slide cover", "slide active")?;
    Ok(())
}

#[test]
fn repeated_slide_surface_clicks_keep_every_listener_and_advance_all_slides() -> TestResult {
    let filler = (0..80).map(|_| "<i></i>").collect::<String>();
    let document = REPEATED_SLIDE_DOCUMENT_TEMPLATE.replace("<!-- filler -->", &filler);
    let mut session = start(&document)?;

    for (active, page) in [("one", "2"), ("two", "3"), ("three", "4")] {
        click_element(&mut session, active)?;
        let snapshot = session.runtime.snapshot().map_err(to_string)?;
        assert!(
            snapshot.contains(&format!(r#"id="page">{page}</span>"#)),
            "{snapshot}"
        );
    }
    Ok(())
}

fn assert_slide_state(
    session: &super::super::super::HtmlInteractiveSession,
    page: &str,
    first_class: &str,
    second_class: &str,
) -> TestResult {
    let snapshot = session.runtime.snapshot().map_err(to_string)?;
    assert!(
        snapshot.contains(&format!(r#"id="page">{page}</span>"#)),
        "{snapshot}"
    );
    assert!(
        snapshot.contains(&format!(r#"id="first" class="{first_class}""#)),
        "{snapshot}"
    );
    assert!(
        snapshot.contains(&format!(r#"id="second" class="{second_class}""#)),
        "{snapshot}"
    );
    Ok(())
}
