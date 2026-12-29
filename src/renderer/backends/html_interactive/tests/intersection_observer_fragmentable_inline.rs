use super::*;

#[test]
fn fragmentable_inline_target_uses_union_area_and_ancestor_clip_in_real_host() -> TestResult {
    let session = start_with_viewport(fragmentable_inline_document(), 80, 100)?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;
    let ratio = observed_number(&snapshot, "data-fragment-ratio")?;
    let intersection_height = observed_number(&snapshot, "data-fragment-height")?;
    let intersection_width = observed_number(&snapshot, "data-fragment-width")?;
    let bounding_height = observed_number(&snapshot, "data-fragment-bounding-height")?;
    let bounding_width = observed_number(&snapshot, "data-fragment-bounding-width")?;

    assert!(
        ratio > 0.0 && ratio < 1.0,
        "the clipped first inline fragment must be a strict subset of the target union: {snapshot}"
    );
    assert!(
        intersection_height > 0.0 && intersection_height < 40.0,
        "the intersection must use the visible fragment, not the target's union bounding box: {snapshot}"
    );
    let expected_ratio =
        intersection_width * intersection_height / (bounding_width * bounding_height);
    assert!(
        (ratio - expected_ratio).abs() < 0.0001,
        "the ratio denominator must be the target boundingClientRect area: expected {expected_ratio}, got {ratio}: {snapshot}"
    );
    Ok(())
}

#[test]
fn fragmentable_inline_line_break_retains_line_height_in_real_host() -> TestResult {
    let session = start_with_viewport(fragmentable_inline_line_break_document(), 80, 100)?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;
    let bounding_width = observed_number(&snapshot, "data-line-break-bounding-width")?;
    let bounding_height = observed_number(&snapshot, "data-line-break-bounding-height")?;

    assert_eq!(
        bounding_width, 0.0,
        "a line break has no inline width: {snapshot}"
    );
    assert!(
        bounding_height > 0.0,
        "a line break must retain its line-height fragment: {snapshot}"
    );
    Ok(())
}

#[test]
fn fragmentable_inline_consecutive_line_breaks_retain_each_line_height_in_real_host() -> TestResult
{
    let session = start_with_viewport(
        fragmentable_inline_consecutive_line_breaks_document(),
        80,
        100,
    )?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;
    let bounding_width = observed_number(&snapshot, "data-line-breaks-bounding-width")?;
    let bounding_height = observed_number(&snapshot, "data-line-breaks-bounding-height")?;

    assert_eq!(
        bounding_width, 0.0,
        "consecutive line breaks have no inline width: {snapshot}"
    );
    assert_eq!(
        bounding_height, 48.0,
        "each consecutive line break must retain its line-height fragment: {snapshot}"
    );
    Ok(())
}

fn fragmentable_inline_document() -> &'static str {
    r##"<style>
html, body { margin: 0; }
#root { width: 80px; height: 20px; overflow: hidden; }
</style>
<div id=root><span id=target>one two three four five six seven eight</span></div><p id=observed></p>
<script>
const observed = document.getElementById("observed");
new IntersectionObserver((entries) => {
  const entry = entries[0];
  observed.setAttribute("data-fragment-ratio", entry.intersectionRatio);
  observed.setAttribute("data-fragment-height", entry.intersectionRect.height);
  observed.setAttribute("data-fragment-width", entry.intersectionRect.width);
  observed.setAttribute("data-fragment-bounding-height", entry.boundingClientRect.height);
  observed.setAttribute("data-fragment-bounding-width", entry.boundingClientRect.width);
}, { root: document.getElementById("root") }).observe(document.getElementById("target"));
</script>"##
}

fn fragmentable_inline_line_break_document() -> &'static str {
    r##"<style>
html, body { margin: 0; }
#target { line-height: 24px; }
</style>
<span id=target><br></span><p id=observed></p>
<script>
const observed = document.getElementById("observed");
new IntersectionObserver((entries) => {
  const rect = entries[0].boundingClientRect;
  observed.setAttribute("data-line-break-bounding-width", rect.width);
  observed.setAttribute("data-line-break-bounding-height", rect.height);
}).observe(document.getElementById("target"));
</script>"##
}

fn fragmentable_inline_consecutive_line_breaks_document() -> &'static str {
    r##"<style>
html, body { margin: 0; }
#target { line-height: 24px; }
</style>
<span id=target><br><br></span><p id=observed></p>
<script>
const observed = document.getElementById("observed");
new IntersectionObserver((entries) => {
  const rect = entries[0].boundingClientRect;
  observed.setAttribute("data-line-breaks-bounding-width", rect.width);
  observed.setAttribute("data-line-breaks-bounding-height", rect.height);
}).observe(document.getElementById("target"));
</script>"##
}
