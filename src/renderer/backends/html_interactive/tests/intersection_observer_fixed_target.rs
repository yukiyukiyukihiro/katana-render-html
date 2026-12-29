use super::*;

#[test]
fn explicit_root_accepts_fixed_target_within_transformed_containing_block() -> TestResult {
    let session = start_with_viewport(
        transformed_containing_block_fixed_target_document(),
        160,
        100,
    )?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;

    assert!(
        snapshot.contains(r##"data-transformed-fixed="true:1""##),
        "a fixed target positioned by a transformed ancestor inside the element root must intersect: {snapshot}"
    );
    assert!(
        snapshot.contains(r##"data-transformed-fixed-intersection="120:20""##),
        "a transformed containing block must preserve the fixed target intersection geometry: {snapshot}"
    );
    Ok(())
}

#[test]
fn identity_translate_keeps_fixed_target_in_its_containing_block_through_scroll() -> TestResult {
    let mut session = start_with_viewport(
        identity_translated_containing_block_fixed_target_document(),
        160,
        100,
    )?;
    assert_identity_translated_fixed(&session, "true:1", "150")?;

    session
        .dispatch_input(HtmlBrowserInput::Scroll {
            delta_x: 0.0,
            delta_y: 100.0,
        })
        .map_err(to_string)?;
    assert_identity_translated_fixed(&session, "true:1", "150")?;
    Ok(())
}

#[test]
fn explicit_root_rejects_absolute_target_inside_fixed_ancestor() -> TestResult {
    let session = start_with_viewport(fixed_ancestor_absolute_target_document(), 160, 100)?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;

    assert!(
        snapshot.contains(r##"data-fixed-absolute="false:0""##),
        "an absolute target inside a fixed ancestor must remain outside its element root: {snapshot}"
    );
    assert!(
        snapshot.contains(r##"data-fixed-absolute-intersection="0:0""##),
        "a fixed-ancestor absolute target must have an empty intersection: {snapshot}"
    );
    Ok(())
}

fn transformed_containing_block_fixed_target_document() -> &'static str {
    r##"<style>
html, body { margin: 0; }
#root { width: 120px; height: 80px; }
#transformed { transform: rotate(0deg); width: 120px; height: 20px; }
#transformed-fixed { position: fixed; top: 0; left: 0; width: 120px; height: 20px; }
</style>
<div id=root><div id=transformed><div id=transformed-fixed>Transformed fixed</div></div></div><p id=observed></p>
<script>
const root = document.getElementById("root");
new IntersectionObserver((entries) => {
  const entry = entries[0];
  const observed = document.getElementById("observed");
  observed.setAttribute("data-transformed-fixed", `${entry.isIntersecting}:${entry.intersectionRatio}`);
  observed.setAttribute("data-transformed-fixed-intersection", `${entry.intersectionRect.width}:${entry.intersectionRect.height}`);
}, { root }).observe(document.getElementById("transformed-fixed"));
</script>"##
}

fn identity_translated_containing_block_fixed_target_document() -> &'static str {
    r##"<style>
html, body { margin: 0; }
#root { width: 120px; }
#spacer { height: 150px; }
#translated { transform: translateX(0); width: 120px; height: 20px; }
#identity-translated-fixed { position: fixed; top: 0; left: 0; width: 120px; height: 20px; }
</style>
<div id=root><div id=spacer></div><div id=translated><div id=identity-translated-fixed>Identity translated fixed</div></div></div><p id=observed></p>
<script>
const root = document.getElementById("root");
new IntersectionObserver((entries) => {
  const entry = entries[0];
  const observed = document.getElementById("observed");
  observed.setAttribute("data-identity-translated-fixed", `${entry.isIntersecting}:${entry.intersectionRatio}`);
  observed.setAttribute("data-identity-translated-fixed-y", entry.boundingClientRect.y);
}, { root }).observe(document.getElementById("identity-translated-fixed"));
</script>"##
}

fn fixed_ancestor_absolute_target_document() -> &'static str {
    r##"<style>
html, body { margin: 0; }
#root { width: 120px; height: 80px; }
#fixed-ancestor { position: fixed; top: 0; left: 0; width: 120px; height: 20px; }
#fixed-absolute { position: absolute; top: 0; left: 0; width: 120px; height: 20px; }
</style>
<div id=root><div id=fixed-ancestor><div id=fixed-absolute>Fixed absolute</div></div></div><p id=observed></p>
<script>
const root = document.getElementById("root");
new IntersectionObserver((entries) => {
  const entry = entries[0];
  const observed = document.getElementById("observed");
  observed.setAttribute("data-fixed-absolute", `${entry.isIntersecting}:${entry.intersectionRatio}`);
  observed.setAttribute("data-fixed-absolute-intersection", `${entry.intersectionRect.width}:${entry.intersectionRect.height}`);
}, { root }).observe(document.getElementById("fixed-absolute"));
</script>"##
}

fn assert_identity_translated_fixed(
    session: &super::super::super::HtmlInteractiveSession,
    expected_intersection: &str,
    expected_y: &str,
) -> TestResult {
    let snapshot = session.runtime.snapshot().map_err(to_string)?;
    assert!(
        snapshot.contains(&format!(
            r##"data-identity-translated-fixed="{expected_intersection}""##
        )),
        "the identity translate fixed descendant must retain its element root: {snapshot}"
    );
    assert!(
        snapshot.contains(&format!(
            r##"data-identity-translated-fixed-y="{expected_y}""##
        )),
        "the identity translate fixed descendant must keep its containing block coordinate: {snapshot}"
    );
    Ok(())
}
