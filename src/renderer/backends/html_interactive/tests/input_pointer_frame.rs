use super::super::super::html_browser::HtmlBrowserInput;
use super::super::HtmlInteractiveSession;
use super::support::{TestResult, click_element, start};

#[test]
fn input_pointer_focus_error_prevents_click_event() -> TestResult {
    let html = r#"<input id="field"><p id="events"></p><script>
const field = document.getElementById('field');
const events = document.getElementById('events');
field.addEventListener('focus', () => { events.textContent += 'focus|'; throw new Error('input focus failed'); });
field.addEventListener('click', () => { events.textContent += 'click|'; });
</script>"#;
    let mut session = start(html)?;
    let result = click_element(&mut session, "field");
    assert_listener_failure(&mut session, result, "input focus failed", "focus|")
}

#[test]
fn typed_input_change_error_prevents_following_focus_and_click() -> TestResult {
    let html = r#"<input id="field"><button id="next">Next</button><p id="events"></p><script>
const field = document.getElementById('field');
const next = document.getElementById('next');
const events = document.getElementById('events');
field.addEventListener('change', () => { events.textContent += 'change|'; throw new Error('input change failed'); });
field.addEventListener('blur', () => { events.textContent += 'blur|'; });
next.addEventListener('focus', () => { events.textContent += 'focus|'; });
next.addEventListener('click', () => { events.textContent += 'click|'; });
</script>"#;
    let mut session = start(html)?;
    click_element(&mut session, "field")?;
    session
        .dispatch_input(HtmlBrowserInput::Text {
            text: "typed".to_owned(),
        })
        .map_err(|error| error.to_string())?;
    let result = click_element(&mut session, "next");
    assert_listener_failure(&mut session, result, "input change failed", "change|")
}

#[test]
fn input_listener_error_keeps_typed_dom_value() -> TestResult {
    let html = r#"<input id="field"><p id="events"></p><script>
const field = document.getElementById('field');
const events = document.getElementById('events');
field.addEventListener('input', () => { events.textContent += 'input|'; throw new Error('input listener failed'); });
</script>"#;
    let mut session = start(html)?;
    click_element(&mut session, "field")?;
    let result = session
        .dispatch_input(HtmlBrowserInput::Text {
            text: "typed".to_owned(),
        })
        .map_err(|error| error.to_string());
    assert_listener_failure(&mut session, result, "input listener failed", "input|")?;
    let value = session
        .runtime
        .observe_feature_state("document.getElementById('field').value")
        .map_err(|error| error.to_string())?;
    assert_eq!(value, "typed");
    Ok(())
}

#[test]
fn keyup_listener_error_keeps_event_without_rendering() -> TestResult {
    let html = r#"<input id="field"><p id="events"></p><script>
const field = document.getElementById('field');
const events = document.getElementById('events');
field.addEventListener('keyup', () => { events.textContent += 'keyup|'; throw new Error('keyup listener failed'); });
</script>"#;
    let mut session = start(html)?;
    click_element(&mut session, "field")?;
    let generation = session.generation;
    let result = session
        .dispatch_input(HtmlBrowserInput::KeyUp {
            key: "A".to_owned(),
        })
        .map_err(|error| error.to_string());
    assert_listener_failure(&mut session, result, "keyup listener failed", "keyup|")?;
    assert_eq!(session.generation, generation);
    Ok(())
}

fn assert_listener_failure(
    session: &mut HtmlInteractiveSession,
    result: TestResult,
    message: &str,
    expected_events: &str,
) -> TestResult {
    let error = result.err().ok_or("listener error was not propagated")?;
    assert!(error.contains(message), "{error}");
    let events = session
        .runtime
        .observe_feature_state("document.getElementById('events').textContent")
        .map_err(|error| error.to_string())?;
    assert_eq!(events, expected_events);
    Ok(())
}

#[test]
fn blank_pointer_activation_blurs_once() -> TestResult {
    let mut session = start("<input id=field>")?;
    click_element(&mut session, "field")?;
    let generation = session.generation;

    session
        .dispatch_input(HtmlBrowserInput::PointerDown {
            x: 319.0,
            y: 239.0,
            button: 0,
        })
        .map_err(|error| error.to_string())?;
    session
        .dispatch_input(HtmlBrowserInput::PointerUp {
            x: 319.0,
            y: 239.0,
            button: 0,
        })
        .map_err(|error| error.to_string())?;

    assert_eq!(session.generation, generation + 1);
    assert_eq!(session.focused_node, None);
    Ok(())
}

#[path = "input_pointer_frame_focus_render.rs"]
mod focus_render;
