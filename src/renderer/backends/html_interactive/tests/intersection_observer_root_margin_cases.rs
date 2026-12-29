use super::*;

#[test]
fn element_root_margin_is_not_clipped_by_the_root_overflow() -> TestResult {
    let session = start_with_viewport(root_margin_with_overflow_document(), 160, 100)?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;

    assert!(
        snapshot.contains(r##"data-margin-target="true:1""##),
        "the element root's own overflow clip must not trim its expanded root margin: {snapshot}"
    );
    Ok(())
}

#[test]
fn root_margin_expands_a_degenerate_overflow_root() -> TestResult {
    let session = start_with_viewport(degenerate_overflow_root_margin_document(), 160, 100)?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;

    assert!(
        snapshot.contains(r##"data-degenerate-margin-target="true:1""##),
        "positive root margins must expand a zero-width overflow root into an intersectable area: {snapshot}"
    );
    Ok(())
}

#[test]
fn over_shrunk_root_margin_remains_empty_in_real_host() -> TestResult {
    let session = start_with_viewport(over_shrunk_root_margin_document(), 160, 120)?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;

    assert!(
        snapshot.contains(r##"data-target="false:0""##),
        "a root margin that crosses both root axes must remain non-intersecting: {snapshot}"
    );
    assert!(
        snapshot.contains(r##"data-intersection="0:0""##),
        "an over-shrunk root margin must produce an empty intersection rectangle: {snapshot}"
    );
    Ok(())
}

#[test]
fn over_shrunk_root_margin_stays_empty_through_an_overflow_ancestor() -> TestResult {
    let session = start_with_viewport(
        over_shrunk_root_margin_with_ancestor_clip_document(),
        160,
        120,
    )?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;

    assert!(
        snapshot.contains(r##"data-target="false:0""##),
        "an overflow ancestor must not revive a root whose negative margin crossed both axes: {snapshot}"
    );
    assert!(
        snapshot.contains(r##"data-intersection="0:0""##),
        "a crossed root must keep an empty intersection after ancestor clipping: {snapshot}"
    );
    Ok(())
}

fn root_margin_with_overflow_document() -> &'static str {
    r##"<style>
html, body { margin: 0; }
#root { position: relative; width: 80px; height: 20px; overflow: hidden; }
#margin-target { position: absolute; top: -5px; left: 0; width: 80px; height: 10px; }
</style>
<div id=root><div id=margin-target>Margin target</div></div><p id=observed></p>
<script>
const root = document.getElementById("root");
new IntersectionObserver((entries) => {
  const entry = entries[0];
  document.getElementById("observed").setAttribute("data-margin-target", `${entry.isIntersecting}:${entry.intersectionRatio}`);
}, { root, rootMargin: "10px" }).observe(document.getElementById("margin-target"));
</script>"##
}

fn degenerate_overflow_root_margin_document() -> &'static str {
    r##"<style>
html, body { margin: 0; }
#root { position: relative; width: 0; height: 20px; overflow: hidden; }
#target { position: absolute; top: 0; left: -5px; width: 5px; height: 20px; }
</style>
<div id=root><div id=target>Margin target</div></div><p id=observed></p>
<script>
const root = document.getElementById("root");
new IntersectionObserver((entries) => {
  const entry = entries[0];
  document.getElementById("observed").setAttribute("data-degenerate-margin-target", `${entry.isIntersecting}:${entry.intersectionRatio}`);
}, { root, rootMargin: "0px 10px" }).observe(document.getElementById("target"));
</script>"##
}

fn over_shrunk_root_margin_document() -> &'static str {
    dimensional_target_document!(
        r##"<style>
html, body { margin: 0; }
#root { position: relative; width: 100px; height: 100px; }
#target { position: absolute; left: 40px; top: 40px; width: 20px; height: 20px; }
</style>
<div id=root><div id=target>Central target</div></div><p id=observed></p>
"##,
        "const observed = document.getElementById(\"observed\");\n",
        "",
        r##"{ root: document.getElementById("root"), rootMargin: "-60px" }"##
    )
}

fn over_shrunk_root_margin_with_ancestor_clip_document() -> &'static str {
    dimensional_target_document!(
        r##"<style>
html, body { margin: 0; }
#root { position: relative; width: 100px; height: 100px; }
#clip { width: 100px; height: 100px; overflow: hidden; }
#target { width: 20px; height: 20px; margin: 40px; }
</style>
<div id=root><div id=clip><div id=target>Central target</div></div></div><p id=observed></p>
"##,
        "const observed = document.getElementById(\"observed\");\n",
        "",
        r##"{ root: document.getElementById("root"), rootMargin: "-60px" }"##
    )
}
