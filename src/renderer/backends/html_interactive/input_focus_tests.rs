use super::super::{HtmlBrowserError, HtmlInteractiveSession};
use crate::renderer::backends::{HtmlBrowserSource, HtmlBrowserViewport};

const VIEWPORT_WIDTH: u32 = 320;
const VIEWPORT_HEIGHT: u32 = 240;

const BLUR_CHANGE_CASES: [(&str, &[&str], &str); 4] = [
    ("untouched", &[], ">initial<"),
    ("empty-text", &[""], ">initial<"),
    ("typed-text", &["typed"], ">changed<"),
    ("typed-then-empty", &["typed", ""], ">changed<"),
];
const BLUR_CHANGE_CONTROLS: [(&str, &str); 3] = [
    ("text", "<input id=target>"),
    ("textarea", "<textarea id=target></textarea>"),
    ("search", "<input id=target type=search>"),
];

#[test]
fn blur_dispatches_change_only_after_text_changes_value() -> Result<(), String> {
    for (control, markup) in BLUR_CHANGE_CONTROLS {
        let html = blur_change_html(markup);
        for (case, texts, expected) in BLUR_CHANGE_CASES {
            let session = blur_input_session(&html, texts)?;
            assert_blur_result(&session, expected, &format!("{control}-{case}"))?;
        }
    }
    Ok(())
}

fn blur_change_html(control_markup: &str) -> String {
    format!(
        r#"{control_markup}<p id=result>initial</p><script>
document.getElementById('target').addEventListener('change', () => {{
  document.getElementById('result').textContent = 'changed';
}});</script>"#
    )
}

fn blur_input_session(html: &str, texts: &[&str]) -> Result<HtmlInteractiveSession, String> {
    use crate::renderer::backends::html_browser::HtmlBrowserInput;
    let mut session = listener_error_session(html).map_err(|error| error.to_string())?;
    let node = session
        .runtime
        .node_for_element_id("target")
        .ok_or("missing input")?;
    session
        .focus_input_without_frame(node.0)
        .map_err(|error| error.to_string())?;
    for &text in texts {
        session
            .dispatch_input(HtmlBrowserInput::Text {
                text: text.to_owned(),
            })
            .map_err(|error| error.to_string())?;
    }
    session
        .update_focus(false)
        .map_err(|error| error.to_string())?;
    Ok(session)
}

fn assert_blur_result(
    session: &HtmlInteractiveSession,
    expected: &str,
    case: &str,
) -> Result<(), String> {
    let snapshot = session
        .runtime
        .snapshot()
        .map_err(|error| error.to_string())?;
    assert!(snapshot.contains(expected), "case={case}: {snapshot}");
    assert_eq!(session.focused_node, None);
    assert_eq!(session.focused_input, None);
    Ok(())
}

#[test]
fn tab_blurs_focus_after_its_real_dom_target_is_removed() -> Result<(), String> {
    let html = r#"<button id=target>Focus</button><script>
document.addEventListener('keydown', event => {
  if (event.key === 'Tab') document.getElementById('target').remove();
});
</script>"#;
    let mut session = listener_error_session(html).map_err(|error| error.to_string())?;
    let node = session
        .runtime
        .node_for_element_id("target")
        .ok_or("missing focus target")?;
    session
        .focus_node(node.0, false)
        .map_err(|error| error.to_string())?;
    assert_eq!(session.focused_node, Some(node.0));
    session
        .dispatch_key_down("Tab".to_string())
        .map_err(|error| error.to_string())?;
    assert_eq!(session.focused_node, None);
    assert!(!session.focus_visible);
    Ok(())
}

#[path = "input_focus_listener_commit_tests.rs"]
mod listener_commit;
use listener_commit::listener_error_session;
