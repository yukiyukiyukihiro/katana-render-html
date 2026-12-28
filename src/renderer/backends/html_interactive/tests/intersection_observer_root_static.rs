use super::*;

#[test]
fn explicit_fixed_root_accepts_its_static_descendant() -> TestResult {
    let session = start_with_viewport(fixed_root_static_descendant_document(), 160, 100)?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;

    assert!(
        snapshot.contains(r##"data-fixed-root-child="true:1""##),
        "a static descendant of a fixed element root must remain inside that root: {snapshot}"
    );
    Ok(())
}

#[test]
fn explicit_absolute_root_accepts_its_static_descendant() -> TestResult {
    let session = start_with_viewport(absolute_root_static_descendant_document(), 160, 100)?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;

    assert!(
        snapshot.contains(r##"data-absolute-root-child="true:1""##),
        "a static descendant of an absolute element root must remain inside that root: {snapshot}"
    );
    Ok(())
}

#[test]
fn zero_sized_overflow_root_does_not_resurrect_a_distant_target() -> TestResult {
    let session = start_with_viewport(zero_sized_overflow_root_document(), 160, 100)?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;

    assert!(
        snapshot.contains(r##"data-target="false:0""##),
        "a zero-sized overflow root must not make a distant target intersect: {snapshot}"
    );
    assert!(
        snapshot.contains(r##"data-intersection="0:0""##),
        "a zero-sized overflow root must produce an empty intersection: {snapshot}"
    );
    Ok(())
}

#[test]
fn collapsed_root_margin_does_not_resurrect_a_distant_target() -> TestResult {
    let session = start_with_viewport(collapsed_root_margin_document(), 160, 100)?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;

    assert!(
        snapshot.contains(r##"data-target="false:0""##),
        "a point-sized root margin must not make a distant target intersect: {snapshot}"
    );
    assert!(
        snapshot.contains(r##"data-intersection="0:0""##),
        "a point-sized root margin must produce an empty intersection: {snapshot}"
    );
    Ok(())
}

fn fixed_root_static_descendant_document() -> &'static str {
    r##"<style>
html, body { margin: 0; }
#root { position: fixed; top: 0; left: 0; width: 120px; height: 20px; }
#child { width: 120px; height: 20px; }
</style>
<div id=root><div id=child>Fixed root child</div></div><p id=observed></p>
<script>
const root = document.getElementById("root");
const observed = document.getElementById("observed");
new IntersectionObserver((entries) => {
  const entry = entries[0];
  observed.setAttribute("data-fixed-root-child", `${entry.isIntersecting}:${entry.intersectionRatio}`);
}, { root }).observe(document.getElementById("child"));
</script>"##
}

fn absolute_root_static_descendant_document() -> &'static str {
    r##"<style>
html, body { margin: 0; }
#outer { position: relative; width: 120px; height: 20px; }
#root { position: absolute; top: 0; left: 0; width: 120px; height: 20px; }
#child { width: 120px; height: 20px; }
</style>
<div id=outer><div id=root><div id=child>Absolute root child</div></div></div><p id=observed></p>
<script>
const root = document.getElementById("root");
new IntersectionObserver((entries) => {
  const entry = entries[0];
  document.getElementById("observed").setAttribute("data-absolute-root-child", `${entry.isIntersecting}:${entry.intersectionRatio}`);
}, { root }).observe(document.getElementById("child"));
</script>"##
}

fn zero_sized_overflow_root_document() -> &'static str {
    dimensional_target_document!(
        r##"<style>
html, body { margin: 0; }
#root { position: relative; width: 0; height: 0; overflow: hidden; }
#target { position: absolute; left: 100px; top: 100px; width: 20px; height: 20px; }
</style>
<div id=root><div id=target>Distant target</div></div><p id=observed></p>
"##,
        "const root = document.getElementById(\"root\");\n",
        "  const observed = document.getElementById(\"observed\");\n",
        "{ root }"
    )
}

fn collapsed_root_margin_document() -> &'static str {
    dimensional_target_document!(
        r##"<style>
html, body { margin: 0; }
#root { position: relative; width: 100px; height: 100px; }
#target { position: absolute; left: 100px; top: 100px; width: 20px; height: 20px; }
</style>
<div id=root><div id=target>Distant target</div></div><p id=observed></p>
"##,
        "const root = document.getElementById(\"root\");\n",
        "  const observed = document.getElementById(\"observed\");\n",
        r##"{ root, rootMargin: "-50px" }"##
    )
}
