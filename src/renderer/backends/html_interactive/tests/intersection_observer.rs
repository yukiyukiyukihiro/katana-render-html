use super::support::{TestResult, click_element, start_with_viewport, to_string};
use crate::renderer::backends::html_browser::HtmlBrowserInput;

macro_rules! target_observer_document {
    ($layout:literal, $options:literal) => {
        concat!(
            $layout,
            r##"<script>
const root = document.getElementById("root");
new IntersectionObserver((entries) => {
  const entry = entries[0];
  document.getElementById("observed").setAttribute("data-target", `${entry.isIntersecting}:${entry.intersectionRatio}`);
}, "##,
            $options,
            r##").observe(document.getElementById("target"));
</script>"##
        )
    };
}

macro_rules! dimensional_target_document {
    ($layout:literal, $bindings:literal, $entry_bindings:literal, $options:literal) => {
        concat!(
            $layout,
            "<script>\n",
            $bindings,
            "new IntersectionObserver((entries) => {\n  const entry = entries[0];\n",
            $entry_bindings,
            r##"  observed.setAttribute("data-target", `${entry.isIntersecting}:${entry.intersectionRatio}`);
  observed.setAttribute("data-intersection", `${entry.intersectionRect.width}:${entry.intersectionRect.height}`);
}, "##,
            $options,
            r##").observe(document.getElementById("target"));
</script>"##
        )
    };
}

#[test]
fn empty_inline_target_uses_its_insertion_position() -> TestResult {
    let session = start_with_viewport(empty_inline_document(), 100, 100)?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;

    assert!(
        snapshot.contains(r##"data-empty="false:0"##),
        "an empty inline target below the viewport must not intersect at the viewport origin: {snapshot}"
    );
    assert!(
        snapshot.contains(r##"data-empty-rect="0:120:0:0"##),
        "an empty inline target must retain its insertion position: {snapshot}"
    );
    Ok(())
}

#[test]
fn edge_adjacent_target_keeps_its_intersection_coordinates() -> TestResult {
    let session = start_with_viewport(edge_adjacent_document(), 100, 100)?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;

    assert!(
        snapshot.contains(r##"data-edge="true:0""##),
        "an edge-adjacent target must intersect at ratio zero: {snapshot}"
    );
    assert!(
        snapshot.contains(r##"data-edge-rect="100:0:0:20""##),
        "an edge-adjacent intersection must retain its zero-width edge coordinates: {snapshot}"
    );
    Ok(())
}

fn empty_inline_document() -> &'static str {
    r##"<style>
html, body { margin: 0; }
#spacer { height: 120px; }
</style>
<div id=spacer></div><span id=empty></span><p id=observed></p>
<script>
new IntersectionObserver((entries) => {
  const entry = entries[0];
  const observed = document.getElementById("observed");
  observed.setAttribute("data-empty", `${entry.isIntersecting}:${entry.intersectionRatio}`);
  observed.setAttribute("data-empty-rect", `${entry.boundingClientRect.x}:${entry.boundingClientRect.y}:${entry.boundingClientRect.width}:${entry.boundingClientRect.height}`);
}).observe(document.getElementById("empty"));
</script>"##
}

fn edge_adjacent_document() -> &'static str {
    r##"<style>
html, body { margin: 0; }
#edge { position: absolute; left: 100px; top: 0; width: 20px; height: 20px; }
</style>
<div id=edge>Edge</div><p id=observed></p>
<script>
new IntersectionObserver((entries) => {
  const entry = entries[0];
  const observed = document.getElementById("observed");
  observed.setAttribute("data-edge", `${entry.isIntersecting}:${entry.intersectionRatio}`);
  observed.setAttribute("data-edge-rect", `${entry.intersectionRect.x}:${entry.intersectionRect.y}:${entry.intersectionRect.width}:${entry.intersectionRect.height}`);
}).observe(document.getElementById("edge"));
</script>"##
}

const ROTATED_OVERFLOW_CLIP_DOCUMENT: &str = r##"<style>
html, body { margin: 0; }
#root { position: relative; width: 160px; height: 160px; }
#clip { position: relative; width: 100px; height: 100px; overflow: hidden; transform: rotate(45deg); }
#outside { position: absolute; left: 120px; top: 0; width: 20px; height: 20px; }
#inside { position: absolute; left: 30px; top: 30px; width: 10px; height: 10px; }
</style>
<div id=root><div id=clip><div id=outside>Outside</div><div id=inside>Inside</div></div></div><p id=observed></p>
<script>
const root = document.getElementById("root");
const outside = document.getElementById("outside");
const inside = document.getElementById("inside");
const clip = document.getElementById("clip");
const observer = new IntersectionObserver((entries) => {
  for (const entry of entries) {
    document.getElementById("observed").setAttribute(`data-${entry.target.id}`, `${entry.isIntersecting}:${entry.intersectionRatio}`);
    if (entry.target === outside) {
      const metadataText = __krrNativeDom("intersectionMetadata", outside.__krrNodeId);
      document.getElementById("observed").setAttribute("data-clip-metadata", metadataText);
      const metadata = JSON.parse(metadataText);
      const clips = Array.isArray(metadata?.clips) ? metadata.clips : [];
      const clipMetadata = clips.find((candidate) => String(candidate.owner) === clip.__krrNodeId);
      const corners = clipMetadata?.corners;
      const validCorners =
        Array.isArray(corners) &&
        corners.length === 4 &&
        corners.every((corner) =>
          Array.isArray(corner) && corner.length === 2 && corner.every(Number.isFinite));
      const rotatedCorners =
        validCorners && Math.abs(corners[0][1] - corners[1][1]) > 0.001;
      const observed = document.getElementById("observed");
      observed.setAttribute("data-clip-owner-found", String(Boolean(clipMetadata)));
      observed.setAttribute("data-clip-corners-valid", String(validCorners));
      observed.setAttribute("data-clip-rotated", String(rotatedCorners));
    }
  }
}, { root });
observer.observe(outside);
observer.observe(inside);
</script>"##;

const ROTATED_OVERFLOW_SCROLL_DOCUMENT: &str = r##"<style>
html, body { margin: 0; }
#clip { position: absolute; left: 120px; top: 120px; width: 100px; height: 100px; overflow: hidden; transform: rotate(45deg); }
#overflow { position: absolute; left: -20px; top: -20px; width: 300px; height: 300px; }
</style><div id=clip><div id=overflow>Visible through transformed clip only</div></div>"##;

#[path = "intersection_observer_clip_rounded.rs"]
mod clip_rounded;

#[path = "intersection_observer_inline_wrapped.rs"]
mod inline_wrapped;
use inline_wrapped::observed_number;

#[path = "intersection_observer_fixed_target.rs"]
mod fixed_target;

#[path = "intersection_observer_targets_explicit.rs"]
mod targets_explicit;

#[path = "intersection_observer_root_margin.rs"]
mod root_margin;

#[path = "intersection_observer_root_margin_cases.rs"]
mod root_margin_cases;

#[path = "intersection_observer_scroll_handler.rs"]
mod scroll_handler;

#[path = "intersection_observer_root_static.rs"]
mod root_static;

#[path = "intersection_observer_fragmentable_inline.rs"]
mod fragmentable_inline;

#[path = "intersection_observer_root_bordered.rs"]
mod root_bordered;

#[path = "intersection_observer_post_event.rs"]
mod post_event;

#[path = "intersection_observer_document_root.rs"]
mod document_root;

#[path = "intersection_observer_real_host.rs"]
mod real_host;
