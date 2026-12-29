use super::*;

#[test]
fn text_input_updates_the_v8_backed_dom_and_frame() -> TestResult {
    let mut session = start("<label>Name<input value=initial></label>")?;
    click_first_target(&mut session)?;
    session
        .dispatch_input(HtmlBrowserInput::Text {
            text: " value".to_string(),
        })
        .map_err(to_string)?;
    let nodes = session.runtime.interactive_nodes().map_err(to_string)?;
    assert_eq!(input_value(&nodes), Some("initial value"));
    Ok(())
}

#[test]
fn attribute_selectors_dataset_and_input_toggle_events_repaint_the_dom() -> TestResult {
    let mut session = start(event_document())?;
    assert_initial_status(&session)?;
    click_element(&mut session, "summary")?;
    assert_open_status(&session)?;
    update_event_input(&mut session)?;
    assert_event_input_snapshot(&session)
}

#[test]
fn focused_input_dispatches_keyboard_text_change_and_blur_in_order() -> TestResult {
    let mut session = focus_event_session("<input id=field>")?;

    click_element(&mut session, "field")?;
    click_element(&mut session, "field")?;
    dispatch_committed_input(&mut session)?;

    let snapshot = session.runtime.snapshot().map_err(to_string)?;
    assert!(
        snapshot.contains("focus|keydown:A|input|keyup:A|change|blur|"),
        "{snapshot}"
    );
    Ok(())
}

fn dispatch_committed_input(
    session: &mut super::super::super::HtmlInteractiveSession,
) -> TestResult {
    session
        .dispatch_input(HtmlBrowserInput::KeyDown {
            key: "A".to_string(),
        })
        .map_err(to_string)?;
    session
        .dispatch_input(HtmlBrowserInput::Text {
            text: "a".to_string(),
        })
        .map_err(to_string)?;
    session
        .dispatch_input(HtmlBrowserInput::KeyUp {
            key: "A".to_string(),
        })
        .map_err(to_string)?;
    session
        .dispatch_input(HtmlBrowserInput::Focus { focused: false })
        .map_err(to_string)?;
    Ok(())
}

fn event_document() -> &'static str {
    r#"<p id=status data-status>Initial</p><details id=details><summary id=summary>More</summary><input id=entry value=initial><p id=result>Waiting</p></details><script>
const status = document.querySelector('[data-status]');
const details = document.getElementById('details');
const input = document.getElementById('entry');
const result = document.getElementById('result');
document.body.dataset.ready = 'ready';
status.textContent = document.body.dataset.ready;
details.addEventListener('toggle', (event) => { status.textContent = event.currentTarget.open ? 'open' : 'closed'; });
input.addEventListener('input', (event) => { result.textContent = `input:${event.currentTarget.value}`; });
</script>"#
}

fn assert_initial_status(session: &super::super::super::HtmlInteractiveSession) -> TestResult {
    assert!(
        session
            .runtime
            .snapshot()
            .map_err(to_string)?
            .contains("ready")
    );
    Ok(())
}

fn assert_open_status(session: &super::super::super::HtmlInteractiveSession) -> TestResult {
    assert!(
        session
            .runtime
            .snapshot()
            .map_err(to_string)?
            .contains("open")
    );
    Ok(())
}

fn update_event_input(session: &mut super::super::super::HtmlInteractiveSession) -> TestResult {
    click_element(session, "entry")?;
    session
        .dispatch_input(HtmlBrowserInput::Text {
            text: "!".to_string(),
        })
        .map_err(to_string)
}

fn assert_event_input_snapshot(
    session: &super::super::super::HtmlInteractiveSession,
) -> TestResult {
    let snapshot = session.runtime.snapshot().map_err(to_string)?;
    assert!(snapshot.contains("value=\"initial!\""));
    assert!(snapshot.contains("input:initial!"));
    Ok(())
}

pub(super) fn focus_event_session(
    input_markup: &str,
) -> TestResult<super::super::super::HtmlInteractiveSession> {
    let html = format!(
        "{input_markup}{}",
        r#"<p id=status></p><script>
const field = document.getElementById('field');
const status = document.getElementById('status');
for (const type of ['focus', 'keydown', 'keyup', 'input', 'change', 'blur']) {
  field.addEventListener(type, (event) => {
    status.textContent += `${event.type}${event.key ? ':' + event.key : ''}|`;
  });
}
</script>"#,
    );
    start(&html)
}
