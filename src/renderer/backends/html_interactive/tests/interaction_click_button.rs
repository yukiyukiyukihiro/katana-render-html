use super::*;

#[test]
fn button_click_runs_v8_handler_and_repaints() -> TestResult {
    let mut session = start(button_document())?;
    let before = frame_generation(&session, "initial frame")?;
    click_first_target(&mut session)?;
    let after = frame_generation(&session, "updated frame")?;
    assert!(after > before);
    assert!(
        session
            .runtime
            .snapshot()
            .map_err(to_string)?
            .contains("Done")
    );
    Ok(())
}

#[test]
fn class_list_mutation_recascades_css_after_click() -> TestResult {
    let mut session = start(
        r#"<style>button.active { background: #35a853; color: #ffffff; }</style><button id=run>Run</button><script>document.getElementById('run').addEventListener('click', function () { this.classList.toggle('active'); });</script>"#,
    )?;
    let before = session
        .latest_frame()
        .ok_or_else(|| "initial frame must exist".to_string())?;
    assert!(!frame_contains_rgb(before, [53, 168, 83]));

    click_element(&mut session, "run")?;

    let after = session
        .latest_frame()
        .ok_or_else(|| "updated frame must exist".to_string())?;
    assert!(frame_contains_rgb(after, [53, 168, 83]));
    let snapshot = session.runtime.snapshot().map_err(to_string)?;
    assert!(snapshot.contains(r#"class="active""#), "{snapshot}");
    Ok(())
}

#[test]
fn custom_property_style_mutation_recascades_and_repaints_after_click() -> TestResult {
    let mut session = start(
        r#"<style>#card { --accent: #ef4444; background: var(--accent); width: 80px; height: 40px; }</style>
<div id=card>Card</div><button id=run>Update</button><script>
document.getElementById('run').addEventListener('click', () => {
  document.getElementById('card').style['--accent'] = '#35a853';
});
</script>"#,
    )?;
    let before = session
        .latest_frame()
        .ok_or_else(|| "initial frame must exist".to_string())?;
    assert!(frame_contains_rgb(before, [239, 68, 68]));
    assert!(!frame_contains_rgb(before, [53, 168, 83]));

    click_element(&mut session, "run")?;

    let after = session
        .latest_frame()
        .ok_or_else(|| "updated frame must exist".to_string())?;
    assert!(frame_contains_rgb(after, [53, 168, 83]));
    assert!(!frame_contains_rgb(after, [239, 68, 68]));
    Ok(())
}

fn button_document() -> &'static str {
    r#"<button id=run>Run</button><script>document.getElementById('run').addEventListener('click', () => { const button = document.getElementById('run'); button.textContent = 'Done'; button.style.color = '#0a7a2f'; });</script>"#
}

fn frame_generation(
    session: &super::super::super::HtmlInteractiveSession,
    message: &str,
) -> TestResult<u64> {
    session
        .latest_frame()
        .map(|frame| frame.generation)
        .ok_or_else(|| format!("{message} must exist"))
}
