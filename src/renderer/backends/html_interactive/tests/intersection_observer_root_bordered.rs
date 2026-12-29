use super::*;

#[test]
fn bordered_element_root_uses_its_padding_edge_for_intersection() -> TestResult {
    let session = start_with_viewport(bordered_element_root_document(), 160, 100)?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;

    assert!(
        snapshot.contains(r##"data-target-y-in-root="0:3""##),
        "the target must occupy the root's top border: {snapshot}"
    );
    assert!(
        snapshot.contains(r##"data-target="false:0""##),
        "a target positioned in the root border must not intersect its padding-edge root: {snapshot}"
    );
    assert!(
        snapshot.contains(r##"data-root-metadata="present""##),
        "an element root must expose intersection metadata for its own root bounds: {snapshot}"
    );
    Ok(())
}

#[test]
fn bordered_overflow_root_uses_padding_edge_for_external_positioned_targets() -> TestResult {
    let session = start_with_viewport(
        bordered_overflow_root_with_external_positioned_targets_document(),
        160,
        100,
    )?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;

    assert!(
        snapshot.contains(r##"data-root-clips-overflow="true""##),
        "an overflow root must serialize its own clip metadata: {snapshot}"
    );
    for target in ["absolute", "fixed"] {
        assert!(
            snapshot.contains(&format!(r##"data-{target}-root-bounds="4:4:80:40""##)),
            "a bordered overflow root must expose its padding edge to an external {target} target: {snapshot}"
        );
    }
    Ok(())
}

#[test]
fn element_root_uses_border_box_without_overflow_clip() -> TestResult {
    let session = start_with_viewport(unclipped_bordered_element_root_document(), 160, 100)?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;

    assert!(
        snapshot.contains(r##"data-target="true:1""##),
        "an overflow-visible element root must use its border box for intersection: {snapshot}"
    );
    Ok(())
}

fn bordered_element_root_document() -> &'static str {
    r##"<style>
html, body { margin: 0; }
#root { position: relative; width: 80px; height: 40px; border: 4px solid; overflow: hidden; }
#target { position: absolute; top: -4px; left: 4px; width: 20px; height: 3px; }
</style>
<div id=root><div id=target>Border</div></div><p id=observed></p>
<script>
const root = document.getElementById("root");
new IntersectionObserver((entries) => {
  const entry = entries[0];
  const observed = document.getElementById("observed");
  const rootRect = root.getBoundingClientRect();
  const targetRect = entry.target.getBoundingClientRect();
  observed.setAttribute("data-target-y-in-root", `${targetRect.top - rootRect.top}:${targetRect.bottom - rootRect.top}`);
  observed.setAttribute("data-target", `${entry.isIntersecting}:${entry.intersectionRatio}`);
  observed.setAttribute("data-root-metadata", __krrNativeDom("intersectionMetadata", root.__krrNodeId) === "null" ? "missing" : "present");
}, { root }).observe(document.getElementById("target"));
</script>"##
}

fn bordered_overflow_root_with_external_positioned_targets_document() -> &'static str {
    r##"<style>
html, body { margin: 0; }
#outer { position: relative; width: 120px; height: 80px; }
#root { width: 80px; height: 40px; border: 4px solid; overflow: hidden; }
#absolute { position: absolute; top: 0; left: 0; width: 20px; height: 3px; }
#fixed { position: fixed; top: 0; left: 0; width: 20px; height: 3px; }
</style>
<div id=outer><div id=root><div id=absolute>Absolute</div><div id=fixed>Fixed</div></div></div><p id=observed></p>
<script>
const root = document.getElementById("root");
const observed = document.getElementById("observed");
new IntersectionObserver((entries) => {
  const rootMetadata = JSON.parse(__krrNativeDom("intersectionMetadata", root.__krrNodeId));
  observed.setAttribute("data-root-clips-overflow", String(rootMetadata?.clipsOverflow));
  for (const entry of entries) {
    const bounds = entry.rootBounds;
    observed.setAttribute(`data-${entry.target.id}-root-bounds`, `${bounds.x}:${bounds.y}:${bounds.width}:${bounds.height}`);
  }
}, { root }).observe(document.getElementById("absolute"));
new IntersectionObserver((entries) => {
  for (const entry of entries) {
    const bounds = entry.rootBounds;
    observed.setAttribute(`data-${entry.target.id}-root-bounds`, `${bounds.x}:${bounds.y}:${bounds.width}:${bounds.height}`);
  }
}, { root }).observe(document.getElementById("fixed"));
</script>"##
}

fn unclipped_bordered_element_root_document() -> &'static str {
    target_observer_document!(
        r##"<style>
html, body { margin: 0; }
#root { position: relative; width: 80px; height: 40px; border: 4px solid; }
#target { position: absolute; top: 0; left: 4px; width: 20px; height: 3px; }
</style>
<div id=root><div id=target>Border</div></div><p id=observed></p>
"##,
        "{ root }"
    )
}
