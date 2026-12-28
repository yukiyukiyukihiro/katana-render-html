use super::*;

#[test]
fn rotated_overflow_clip_keeps_its_shape_in_real_host() -> TestResult {
    let session = start_with_viewport(rotated_overflow_clip_document(), 180, 180)?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;

    assert!(
        snapshot.contains(r##"data-outside="false:0""##),
        "a target in the rotated clip AABB but outside its shape must not intersect: {snapshot}"
    );
    let (inside_intersects, inside_ratio) = observed_boolean_number(&snapshot, "data-inside")?;
    assert!(
        inside_intersects && inside_ratio.is_finite() && inside_ratio > 0.0,
        "a target inside the rotated clip must still intersect with a positive ratio: {snapshot}"
    );
    assert!(
        snapshot.contains(r##"data-clip-rotated="true""##),
        "overflow metadata must preserve the clip's rotated corners: {snapshot}"
    );
    Ok(())
}

#[test]
fn rotated_overflow_clip_bounds_real_session_scroll_extent() -> TestResult {
    let mut session = start_with_viewport(ROTATED_OVERFLOW_SCROLL_DOCUMENT, 160, 160)?;
    let expected_extent = 120.0 + 50.0 * (1.0 + std::f32::consts::SQRT_2);
    assert!((session.scroll_geometry.content_width - expected_extent).abs() < 0.5);
    assert!((session.scroll_geometry.content_height - expected_extent).abs() < 0.5);

    session
        .dispatch_input(HtmlBrowserInput::Scroll {
            delta_x: 400.0,
            delta_y: 400.0,
        })
        .map_err(to_string)?;
    assert_eq!(session.scroll_geometry.scroll_x, session.max_scroll_x());
    assert_eq!(session.scroll_geometry.scroll_y, session.max_scroll());
    assert_eq!(session.max_scroll_x(), 81.0);
    assert_eq!(session.max_scroll(), 81.0);
    Ok(())
}

#[test]
fn rotated_rounded_overflow_clip_preserves_corner_geometry_in_real_host() -> TestResult {
    let session = start_with_viewport(rotated_rounded_overflow_clip_document(), 180, 180)?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;

    assert!(
        snapshot.contains("data-target=\"true:"),
        "a target inside the rotated rounded clip must intersect: {snapshot}"
    );
    Ok(())
}

#[test]
fn rounded_element_root_clip_excludes_its_corner_in_real_host() -> TestResult {
    let session = start_with_viewport(rounded_element_root_document(), 160, 120)?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;

    assert!(
        snapshot.contains(r##"data-target="false:0""##),
        "a target entirely inside the rectangular corner but outside the rounded root clip must not intersect: {snapshot}"
    );
    Ok(())
}

#[test]
fn rounded_element_root_margin_keeps_its_corner_excluded_in_real_host() -> TestResult {
    let session = start_with_viewport(rounded_element_root_margin_document(), 160, 120)?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;

    assert!(
        snapshot.contains(r##"data-target="false:0""##),
        "a non-zero root margin must preserve the rounded root corner exclusion: {snapshot}"
    );
    Ok(())
}

fn rotated_overflow_clip_document() -> &'static str {
    ROTATED_OVERFLOW_CLIP_DOCUMENT
}

fn rotated_rounded_overflow_clip_document() -> &'static str {
    target_observer_document!(
        r##"<style>
html, body { margin: 0; }
#root { position: relative; width: 160px; height: 160px; }
#clip { position: relative; width: 120px; height: 40px; overflow: hidden; border-radius: 20px; transform: rotate(45deg); }
#target { position: absolute; left: 30px; top: 5px; width: 10px; height: 10px; }
</style>
<div id=root><div id=clip><div id=target>Rounded edge</div></div></div><p id=observed></p>
"##,
        "{ root }"
    )
}

fn rounded_element_root_document() -> &'static str {
    target_observer_document!(
        r##"<style>
html, body { margin: 0; }
#root { position: relative; width: 100px; height: 100px; border-radius: 50%; overflow: hidden; }
#target { position: absolute; left: 0; top: 0; width: 10px; height: 10px; }
</style>
<div id=root><div id=target>Corner</div></div><p id=observed></p>
"##,
        "{ root }"
    )
}

fn rounded_element_root_margin_document() -> &'static str {
    target_observer_document!(
        r##"<style>
html, body { margin: 0; }
#root { position: relative; width: 100px; height: 100px; border-radius: 50%; overflow: hidden; }
#target { position: absolute; left: -10px; top: 0; width: 5px; height: 5px; }
</style>
<div id=root><div id=target>Corner</div></div><p id=observed></p>
"##,
        r##"{ root, rootMargin: "10px" }"##
    )
}

fn observed_boolean_number(snapshot: &str, attribute: &str) -> TestResult<(bool, f32)> {
    let prefix = format!("{attribute}=\"");
    let value = snapshot
        .split(&prefix)
        .nth(1)
        .and_then(|tail| tail.split('\"').next())
        .ok_or_else(|| format!("missing {attribute}: {snapshot}"))?;
    let (boolean, number) = value
        .split_once(':')
        .ok_or_else(|| format!("invalid {attribute} {value:?}: expected bool:number"))?;
    let boolean = match boolean {
        "true" => true,
        "false" => false,
        _ => return Err(format!("invalid {attribute} boolean {boolean:?}")),
    };
    let number = number
        .parse::<f32>()
        .map_err(|error| format!("invalid {attribute} number {number:?}: {error}"))?;
    Ok((boolean, number))
}
