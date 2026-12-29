use super::*;

#[test]
fn post_event_observers_stabilize_two_reflow_rounds_before_the_frame_is_exposed() -> TestResult {
    let mut session = start_with_viewport(post_event_observer_document(), 160, 100)?;

    click_element(&mut session, "trigger")?;

    let snapshot = session.runtime.snapshot().map_err(to_string)?;
    assert!(
        snapshot.contains(r##"id="second" data-observer-stage="second""##),
        "the second observer must see layout produced by the click-triggered first observer: {snapshot}"
    );
    assert!(
        !snapshot.contains("data-observer-stage=\"third\""),
        "the host must bound one event's observer reflow work to two rounds: {snapshot}"
    );
    Ok(())
}

#[test]
fn hidden_and_detached_observer_targets_transition_after_real_host_reflow() -> TestResult {
    let mut session = start_with_viewport(hidden_and_detached_document(), 160, 100)?;

    assert_observer_states(&session, "true:1", "true:1")?;

    dispatch_scroll(&mut session)?;
    dispatch_scroll(&mut session)?;

    assert_observer_states(&session, "false:0", "false:0")
}

fn hidden_and_detached_document() -> &'static str {
    r##"<style>
html, body { margin: 0; }
#hidden, #removed { height: 20px; }
#spacer { height: 400px; }
</style>
<div id=hidden>Hidden</div><div id=removed>Removed</div><div id=spacer></div><p id=observed></p>
<script>
const observed = document.getElementById("observed");
const hidden = document.getElementById("hidden");
const removed = document.getElementById("removed");
const observer = new IntersectionObserver((entries) => {
  for (const entry of entries) {
    observed.setAttribute(`data-${entry.target.id}`, `${entry.isIntersecting}:${entry.intersectionRatio}`);
  }
});
observer.observe(hidden);
observer.observe(removed);
window.addEventListener("scroll", () => {
  hidden.style.display = "none";
  removed.remove();
});
</script>"##
}

fn dispatch_scroll(session: &mut super::super::super::HtmlInteractiveSession) -> TestResult {
    session
        .dispatch_input(HtmlBrowserInput::Scroll {
            delta_x: 0.0,
            delta_y: 10.0,
        })
        .map_err(to_string)
}

fn assert_observer_states(
    session: &super::super::super::HtmlInteractiveSession,
    hidden: &str,
    removed: &str,
) -> TestResult {
    let snapshot = session.runtime.snapshot().map_err(to_string)?;
    assert!(
        snapshot.contains(&format!(r##"data-hidden="{hidden}""##)),
        "expected hidden target to be {hidden}: {snapshot}"
    );
    assert!(
        snapshot.contains(&format!(r##"data-removed="{removed}""##)),
        "expected removed target to be {removed}: {snapshot}"
    );
    Ok(())
}

fn post_event_observer_document() -> &'static str {
    r##"<style>
html, body { margin: 0; }
#first, #second { display: none; height: 20px; }
</style>
<button id=trigger>Trigger</button><div id=first>First</div><div id=second>Second</div>
<script>
const first = document.getElementById("first");
const second = document.getElementById("second");
const third = new IntersectionObserver((entries) => {
  if (entries.some((entry) => entry.isIntersecting)) second.setAttribute("data-observer-stage", "third");
});
const secondObserver = new IntersectionObserver((entries) => {
  if (entries.some((entry) => entry.isIntersecting)) {
    second.setAttribute("data-observer-stage", "second");
    third.observe(second);
  }
});
const firstObserver = new IntersectionObserver((entries) => {
  if (entries.some((entry) => entry.isIntersecting)) {
    first.style.display = "block";
    secondObserver.observe(first);
  }
});
document.getElementById("trigger").addEventListener("click", () => firstObserver.observe(document.getElementById("trigger")));
</script>"##
}
