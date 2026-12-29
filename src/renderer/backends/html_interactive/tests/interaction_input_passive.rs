use super::*;

#[test]
fn enter_commits_a_dirty_input_once_without_dropping_focus() -> TestResult {
    let mut session = start(
        r#"<input id=field><p id=status></p><script>
const field = document.getElementById('field');
const status = document.getElementById('status');
for (const type of ['input', 'keydown', 'keyup', 'change', 'blur']) {
  field.addEventListener(type, (event) => {
    status.textContent += `${event.type}${event.key ? ':' + event.key : ''}|`;
  });
}
</script>"#,
    )?;

    click_element(&mut session, "field")?;
    dispatch_enter_commit_sequence(&mut session)?;

    let snapshot = session.runtime.snapshot().map_err(to_string)?;
    assert_eq!(snapshot.matches("change|").count(), 1, "{snapshot}");
    assert!(
        snapshot.contains("input|keydown:Enter|change|keyup:Enter|blur|"),
        "{snapshot}"
    );
    Ok(())
}

fn dispatch_enter_commit_sequence(
    session: &mut super::super::super::HtmlInteractiveSession,
) -> TestResult {
    for input in [
        HtmlBrowserInput::Text {
            text: "committed".to_string(),
        },
        HtmlBrowserInput::KeyDown {
            key: "Enter".to_string(),
        },
        HtmlBrowserInput::KeyUp {
            key: "Enter".to_string(),
        },
        HtmlBrowserInput::Focus { focused: false },
    ] {
        session.dispatch_input(input).map_err(to_string)?;
    }
    Ok(())
}

#[test]
fn passive_invalid_and_unfocused_input_paths_preserve_runtime_ownership() -> TestResult {
    let mut session = start("<input id=entry value=initial><button id=action>Run</button>")?;
    let initial = session
        .latest_frame()
        .map(|frame| frame.generation)
        .ok_or_else(|| "initial frame must exist".to_string())?;
    dispatch_passive_input_events(&mut session)?;
    assert_click_miss_and_mismatch(&mut session)?;
    assert_focus_loss_blocks_text(&mut session, initial)?;
    assert_invalid_pointer_is_rejected(&mut session);
    Ok(())
}

fn dispatch_passive_input_events(
    session: &mut super::super::super::HtmlInteractiveSession,
) -> TestResult {
    dispatch_inputs(session, passive_text_events())?;
    dispatch_inputs(session, secondary_pointer_events())?;
    assert_eq!(
        input_value(&session.runtime.interactive_nodes().map_err(to_string)?),
        Some("initial")
    );
    Ok(())
}

fn passive_text_events() -> [HtmlBrowserInput; 5] {
    [
        HtmlBrowserInput::Focus { focused: true },
        HtmlBrowserInput::PointerMove { x: 4.0, y: 4.0 },
        HtmlBrowserInput::KeyDown {
            key: "Escape".to_string(),
        },
        HtmlBrowserInput::KeyUp {
            key: "Escape".to_string(),
        },
        HtmlBrowserInput::Text {
            text: " ignored".to_string(),
        },
    ]
}

fn secondary_pointer_events() -> [HtmlBrowserInput; 2] {
    [
        HtmlBrowserInput::PointerDown {
            x: 4.0,
            y: 4.0,
            button: 1,
        },
        HtmlBrowserInput::PointerUp {
            x: 4.0,
            y: 4.0,
            button: 1,
        },
    ]
}

fn assert_focus_loss_blocks_text(
    session: &mut super::super::super::HtmlInteractiveSession,
    initial: u64,
) -> TestResult {
    click_element(session, "entry")?;
    session
        .dispatch_input(HtmlBrowserInput::Focus { focused: false })
        .map_err(to_string)?;
    session
        .dispatch_input(HtmlBrowserInput::Text {
            text: " ignored again".to_string(),
        })
        .map_err(to_string)?;
    assert_eq!(
        input_value(&session.runtime.interactive_nodes().map_err(to_string)?),
        Some("initial")
    );
    assert!(
        session
            .latest_frame()
            .map(|frame| frame.generation > initial)
            .unwrap_or(false)
    );
    Ok(())
}

fn assert_invalid_pointer_is_rejected(session: &mut super::super::super::HtmlInteractiveSession) {
    assert!(matches!(
        session.dispatch_input(HtmlBrowserInput::PointerMove {
            x: f32::NAN,
            y: 0.0,
        }),
        Err(crate::renderer::backends::html_browser::HtmlBrowserError::InvalidInputCoordinates)
    ));
}
