use super::*;

#[test]
fn host_click_uses_dom_event_capture_target_and_stopped_bubbling() -> TestResult {
    let mut session = start(
        r#"<div id=parent><button id=child>Run</button></div><p id=order></p><script>
const parent = document.getElementById('parent');
const child = document.getElementById('child');
const order = document.getElementById('order');
parent.addEventListener('click', () => { order.textContent += 'capture|'; }, true);
child.addEventListener('click', (event) => {
  order.textContent += 'target|';
  event.stopPropagation();
});
parent.addEventListener('click', () => { order.textContent += 'bubble|'; });
</script>"#,
    )?;

    click_element(&mut session, "child")?;

    let snapshot = session.runtime.snapshot().map_err(to_string)?;
    assert!(snapshot.contains("capture|target|"), "{snapshot}");
    assert!(!snapshot.contains("bubble|"), "{snapshot}");
    Ok(())
}

#[test]
fn summary_click_toggles_details_without_host_dom_logic() -> TestResult {
    let mut session = start("<details><summary>More</summary><p>Expanded content</p></details>")?;
    click_first_target(&mut session)?;
    let nodes = session.runtime.interactive_nodes().map_err(to_string)?;
    assert!(has_open_details(&nodes));
    assert!(
        session
            .runtime
            .snapshot()
            .map_err(to_string)?
            .contains("Expanded content")
    );
    Ok(())
}

#[test]
fn checkbox_click_toggles_checked_before_the_javascript_click_listener() -> TestResult {
    let mut session = start(
        r#"<input id=choice type=checkbox style="width:32px;height:32px"><p id=status>unchecked</p><script>
const choice = document.getElementById('choice');
choice.addEventListener('click', () => {
  document.getElementById('status').textContent = choice.checked ? 'checked' : 'unchecked';
});
</script>"#,
    )?;

    click_element(&mut session, "choice")?;

    let snapshot = session.runtime.snapshot().map_err(to_string)?;
    assert!(snapshot.contains("checked=\"\""), "{snapshot}");
    assert!(snapshot.contains(">checked</p>"), "{snapshot}");
    assert!(
        session
            .hit_targets
            .iter()
            .any(|target| matches!(target.kind, HitTargetKind::Checkbox))
    );
    Ok(())
}

#[test]
fn host_scroll_is_dispatched_on_window_without_bubbling_to_body() -> TestResult {
    let mut session = start(
        "<p id=host-scroll>initial</p><div style='height: 1000px'></div><script>document.body.addEventListener('scroll', () => document.getElementById('host-scroll').textContent += '-body'); window.addEventListener('scroll', () => document.getElementById('host-scroll').textContent += '-window');</script>",
    )?;

    session
        .dispatch_input(HtmlBrowserInput::Scroll {
            delta_x: 0.0,
            delta_y: 120.0,
        })
        .map_err(to_string)?;

    let snapshot = session.runtime.snapshot().map_err(to_string)?;
    assert!(snapshot.contains(">initial-window<"), "{snapshot}");
    assert!(!snapshot.contains("-body"), "{snapshot}");
    Ok(())
}

#[test]
fn clamped_host_scroll_does_not_dispatch_a_window_event() -> TestResult {
    let mut session = start(
        "<p id=host-scroll>initial</p><div style='height: 1000px'></div><script>window.addEventListener('scroll', () => document.getElementById('host-scroll').textContent = 'dispatched');</script>",
    )?;

    session
        .dispatch_input(HtmlBrowserInput::Scroll {
            delta_x: 0.0,
            delta_y: -120.0,
        })
        .map_err(to_string)?;

    let snapshot = session.runtime.snapshot().map_err(to_string)?;
    assert!(snapshot.contains(">initial<"), "{snapshot}");
    Ok(())
}
