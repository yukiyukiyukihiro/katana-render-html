use super::*;

#[test]
fn positioned_inline_block_is_excluded_from_parent_inline_fragments() -> TestResult {
    let session = start_with_viewport(positioned_inline_block_document(), 160, 100)?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;
    let bounding_width = observed_number(&snapshot, "data-positioned-inline-width")?;

    assert!(
        bounding_width < 200.0,
        "an out-of-flow inline-block must not widen its parent inline target: {snapshot}"
    );
    Ok(())
}

#[test]
fn empty_inline_parent_ignores_out_of_flow_child_fragments() -> TestResult {
    let session = start_with_viewport(
        empty_inline_parent_with_positioned_children_document(),
        160,
        100,
    )?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;
    let bounding_height = observed_number(&snapshot, "data-empty-positioned-height")?;

    assert_eq!(
        bounding_height, 0.0,
        "out-of-flow children must not inflate an empty inline parent's bounding rect: {snapshot}"
    );
    Ok(())
}

#[test]
fn clipped_wrapped_inline_uses_its_full_bounding_rect_in_real_host() -> TestResult {
    let session = start_with_viewport(clipped_wrapped_inline_document(), 80, 100)?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;
    let intersection_width = observed_number(&snapshot, "data-clipped-intersection-width")?;
    let bounding_width = observed_number(&snapshot, "data-clipped-bounding-width")?;
    let ratio = observed_number(&snapshot, "data-clipped-ratio")?;

    assert!(
        (intersection_width - bounding_width).abs() < 0.0001,
        "clipping a wide line must retain the target bounding width when only a short wrapped line remains visible: {snapshot}"
    );
    assert!(
        ratio > 0.0 && ratio < 1.0,
        "the clipped target must retain a partial intersection ratio: {snapshot}"
    );
    Ok(())
}

#[test]
fn fully_visible_wrapped_inline_target_reaches_threshold_one_in_real_host() -> TestResult {
    let session = start_with_viewport(fully_visible_wrapped_inline_document(), 80, 100)?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;

    assert!(
        snapshot.contains(r##"data-full-fragment-ratio="1""##),
        "a fully visible wrapped inline target must report ratio one: {snapshot}"
    );
    assert!(
        snapshot.contains(r##"data-full-fragment-threshold="true""##),
        "a fully visible wrapped inline target must meet threshold one: {snapshot}"
    );
    Ok(())
}

fn positioned_inline_block_document() -> &'static str {
    r##"<style>
html, body { margin: 0; }
#target { display: inline; }
#absolute { display: inline-block; position: absolute; left: 200px; top: 0; width: 40px; height: 20px; }
#fixed { display: inline-block; position: fixed; left: 300px; top: 0; width: 40px; height: 20px; }
</style>
<span id=target>before<span id=absolute></span><span id=fixed></span>after</span><p id=observed></p>
<script>
const observed = document.getElementById("observed");
new IntersectionObserver((entries) => {
  observed.setAttribute("data-positioned-inline-width", entries[0].boundingClientRect.width);
}).observe(document.getElementById("target"));
</script>"##
}

fn empty_inline_parent_with_positioned_children_document() -> &'static str {
    r##"<style>
html, body { margin: 0; }
#absolute { position: absolute; left: 0; top: 200px; width: 40px; height: 20px; }
#fixed { position: fixed; left: 40px; top: 200px; width: 40px; height: 20px; }
</style>
<span id=target><span id=absolute></span><span id=fixed></span></span><p id=observed></p>
<script>
const observed = document.getElementById("observed");
new IntersectionObserver((entries) => {
  observed.setAttribute("data-empty-positioned-height", entries[0].boundingClientRect.height);
}).observe(document.getElementById("target"));
</script>"##
}

fn clipped_wrapped_inline_document() -> &'static str {
    r##"<style>
html, body { margin: 0; }
#root { width: 80px; height: 20px; overflow: hidden; }
#target { position: relative; top: -20px; }
</style>
<div id=root><span id=target>one two three four five six seven eight</span></div><p id=observed></p>
<script>
const observed = document.getElementById("observed");
new IntersectionObserver((entries) => {
  const entry = entries[0];
  observed.setAttribute("data-clipped-intersection-width", entry.intersectionRect.width);
  observed.setAttribute("data-clipped-bounding-width", entry.boundingClientRect.width);
  observed.setAttribute("data-clipped-ratio", entry.intersectionRatio);
}, { root: document.getElementById("root") }).observe(document.getElementById("target"));
</script>"##
}

fn fully_visible_wrapped_inline_document() -> &'static str {
    r##"<style>
html, body { margin: 0; }
#root { width: 80px; height: 200px; overflow: hidden; }
</style>
<div id=root><span id=target>one two three four five six seven eight</span></div><p id=observed></p>
<script>
const observed = document.getElementById("observed");
new IntersectionObserver((entries) => {
  const entry = entries[0];
  observed.setAttribute("data-full-fragment-ratio", entry.intersectionRatio);
  observed.setAttribute("data-full-fragment-threshold", entry.intersectionRatio >= 1);
}, { root: document.getElementById("root"), threshold: 1 }).observe(document.getElementById("target"));
</script>"##
}

pub(super) fn observed_number(snapshot: &str, attribute: &str) -> TestResult<f32> {
    let prefix = format!("{attribute}=\"");
    let value = snapshot
        .split(&prefix)
        .nth(1)
        .and_then(|tail| tail.split('"').next())
        .ok_or_else(|| format!("missing {attribute}: {snapshot}"))?;
    value
        .parse::<f32>()
        .map_err(|error| format!("invalid {attribute} {value:?}: {error}"))
}
