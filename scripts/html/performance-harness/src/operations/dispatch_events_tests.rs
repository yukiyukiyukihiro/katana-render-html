use super::*;

#[test]
fn dispatches_real_event_order_and_scroll_in_an_actual_session(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut session = open_interaction_session()?;
    let before_generation = frame_generation(&session)?;
    let before_pixels = frame_pixels(&session)?;
    let operation_plan = plan("script-real-events", real_event_stream());
    let result = perform(&mut session, &operation_plan)?;
    assert_dispatched_event_order(&result)?;
    assert!(frame_generation(&session)? > before_generation);
    assert_ne!(frame_pixels(&session)?, before_pixels);
    assert_scroll_dispatch(&mut session)?;
    session.close()?;
    Ok(())
}

fn real_event_stream() -> Vec<CatalogInput> {
    let mut inputs = click_stream(INPUT_X, INPUT_Y);
    inputs.extend([
        CatalogInput::Text {
            text: "入力".to_owned(),
        },
        CatalogInput::KeyDown {
            key: "Shift".to_owned(),
        },
        CatalogInput::KeyUp {
            key: "Shift".to_owned(),
        },
    ]);
    inputs.extend(click_stream(INPUT_X, SUBMIT_Y));
    inputs
}

fn click_stream(x: f32, y: f32) -> Vec<CatalogInput> {
    vec![
        CatalogInput::PointerMove { x, y },
        CatalogInput::PointerDown {
            x,
            y,
            button: POINTER_BUTTON,
        },
        CatalogInput::PointerUp {
            x,
            y,
            button: POINTER_BUTTON,
        },
    ]
}

fn assert_dispatched_event_order(
    result: &serde_json::Value,
) -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(
        result["catalog_operation"]["dispatched_inputs"],
        serde_json::json!([
            "pointer_move",
            "pointer_down",
            "pointer_up",
            "text",
            "key_down",
            "key_up",
            "pointer_move",
            "pointer_down",
            "pointer_up"
        ])
    );
    Ok(())
}

fn assert_scroll_dispatch(
    session: &mut HtmlBrowserSession,
) -> Result<(), Box<dyn std::error::Error>> {
    let before = session
        .latest_frame()
        .ok_or("scroll test session has no frame")?
        .scroll_y;
    let input = CatalogInput::Scroll {
        delta_x: SCROLL_DELTA_X,
        delta_y: SCROLL_DELTA_Y,
    };
    assert_eq!(dispatch_catalog_input(session, &input)?, "scroll");
    let after = session
        .latest_frame()
        .ok_or("scroll dispatch did not produce a frame")?
        .scroll_y;
    assert!(after > before);
    Ok(())
}
