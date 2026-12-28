use super::*;

#[test]
fn static_child_of_positioned_overflow_clip_is_clipped_in_real_host() -> TestResult {
    let session = start_with_viewport(positioned_overflow_static_child_document(), 160, 100)?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;

    assert!(
        snapshot.contains(r##"data-positioned-overflow-child="false:0""##),
        "a static child must inherit its positioned ancestor's overflow clip: {snapshot}"
    );
    Ok(())
}

#[test]
fn asymmetric_border_keeps_the_uncovered_inner_corner_rounded_in_real_host() -> TestResult {
    let session = start_with_viewport(asymmetric_border_root_document(), 160, 120)?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;

    assert!(
        snapshot.contains(r##"data-target="false:0""##),
        "the inner right corner must retain its radius when only the left border is wide: {snapshot}"
    );
    Ok(())
}

#[test]
fn rounded_clip_keeps_corner_radii_when_arc_centers_overlap_in_real_host() -> TestResult {
    let session = start_with_viewport(overlapping_arc_center_document(), 160, 120)?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;

    assert!(
        snapshot.contains(r##"data-bottom-right-start="60:100""##),
        "the bottom-right arc must retain its own radius when its center overlaps the top-right arc: {snapshot}"
    );
    Ok(())
}

fn positioned_overflow_static_child_document() -> &'static str {
    r##"<style>
html, body { margin: 0; }
#root { position: relative; width: 160px; height: 80px; }
#positioned-clip { position: absolute; left: 0; top: 0; width: 80px; height: 20px; overflow: hidden; }
#positioned-overflow-child { width: 20px; height: 20px; margin-left: 100px; }
</style>
<div id=root><div id=positioned-clip><div id=positioned-overflow-child>Clipped child</div></div></div><p id=observed></p>
<script>
new IntersectionObserver((entries) => {
  const entry = entries[0];
  document.getElementById("observed").setAttribute("data-positioned-overflow-child", `${entry.isIntersecting}:${entry.intersectionRatio}`);
}, { root: document.getElementById("root") }).observe(document.getElementById("positioned-overflow-child"));
</script>"##
}

fn asymmetric_border_root_document() -> &'static str {
    r##"<style>
html, body { margin: 0; }
#root { position: relative; width: 100px; height: 100px; border-radius: 20px; border-left: 20px solid; overflow: hidden; }
#target { position: absolute; left: 115px; top: 0; width: 10px; height: 5px; }
</style>
<div id=root><div id=target>Corner</div></div><p id=observed></p>
<script>
const root = document.getElementById("root");
const target = document.getElementById("target");
new IntersectionObserver((entries) => {
  const entry = entries[0];
  const metadata = JSON.parse(__krrNativeDom("intersectionMetadata", target.__krrNodeId));
  document.getElementById("observed").setAttribute("data-meta", JSON.stringify(metadata));
  document.getElementById("observed").setAttribute("data-poly", JSON.stringify(__krrRoundedClipPolygon(metadata.clips[0])));
  document.getElementById("observed").setAttribute("data-target", `${entry.isIntersecting}:${entry.intersectionRatio}`);
}, { root }).observe(target);
</script>"##
}

fn overlapping_arc_center_document() -> &'static str {
    r##"<style>
html, body { margin: 0; }
#root { position: relative; width: 100px; height: 100px; border-radius: 5px 60px 40px 5px / 5px 60px 40px 5px; overflow: hidden; }
#target { position: absolute; left: 50px; top: 50px; width: 10px; height: 10px; }
</style>
<div id=root><div id=target>Corner</div></div><p id=observed></p>
<script>
const clip = {
  corners: [[0, 0], [100, 0], [100, 100], [0, 100]],
  radii: [[5, 5], [40, 60], [40, 40], [5, 5]],
  radiusX: 0,
  radiusY: 0,
};
const point = __krrRoundedClipPolygon(clip)[17];
document.getElementById("observed").setAttribute("data-bottom-right-start", `${Math.round(point.x)}:${Math.round(point.y)}`);
</script>"##
}
