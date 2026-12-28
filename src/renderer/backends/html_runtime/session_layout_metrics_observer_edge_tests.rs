const TARGET_COUNT: usize = 3;
const TOUCHING_WIDTH: f32 = 10.0;
const ZERO_ORIGIN: f32 = 20.0;
const SEPARATED_X: f32 = 150.0;

use super::*;

pub(super) fn start(source: &str) -> super::super::StaticHtmlRuntimeSession {
    let start = StaticHtmlRuntime.start(source);
    assert!(start.is_ok());
    let mut sessions = start.into_iter().collect::<Vec<_>>();
    sessions.remove(0)
}

#[test]
fn intersection_observer_reobserved_after_disconnect_is_refreshed() -> Result<(), HtmlRuntimeError>
{
    let mut session = start(
        r#"<p id="target">target</p><script>
            let notifications = 0;
            const observer = new IntersectionObserver((entries) => {
                notifications += 1;
                entries[0].target.setAttribute("data-notifications", notifications);
            });
            const target = document.getElementById("target");
            observer.observe(target);
            observer.disconnect();
            observer.observe(target);
        </script>"#,
    );

    session.update_layout_metrics(320.0, 240.0, 0.0, [])?;

    assert!(
        session.snapshot()?.contains("data-notifications=\"1\""),
        "re-observing after disconnect must restore refresh registration"
    );
    Ok(())
}

#[test]
fn intersection_observer_distinguishes_touching_and_separated_zero_area_rectangles()
-> Result<(), HtmlRuntimeError> {
    let mut session = start(intersection_observer_geometry_source());
    let boxes = observer_geometry_boxes(&mut session)?;
    session.update_layout_metrics(100.0, 100.0, 0.0, boxes)?;

    let snapshot = session.snapshot()?;
    for (id, expected) in [
        ("touching", "true:0"),
        ("zero", "true:1"),
        ("separated", "false:0"),
    ] {
        assert!(
            snapshot.contains(&format!(r#"id="{id}" data-intersection="{expected}""#)),
            "expected #{id} to report {expected}: {snapshot}"
        );
    }
    Ok(())
}

#[test]
fn intersection_observer_keeps_edge_contact_inside_an_element_root_clip()
-> Result<(), HtmlRuntimeError> {
    let mut session = start(root_clip_edge_contact_source());
    let root = node_id(&mut session, "root")?;
    let clip = node_id(&mut session, "clip")?;
    let target = node_id(&mut session, "target")?;
    apply_root_clip_edge_contact_metrics(&mut session, root, clip, target);

    assert!(
        session
            .snapshot()?
            .contains(r#"id="target" data-intersection="true:0""#),
        "edge contact with a root clipping ancestor must remain intersecting"
    );
    Ok(())
}

fn apply_root_clip_edge_contact_metrics(
    session: &mut super::super::StaticHtmlRuntimeSession,
    root: u64,
    clip: u64,
    target: u64,
) {
    assert!(
        session
            .update_layout_metrics_xy_with_intersection_metadata(
                100.0,
                100.0,
                (0.0, 0.0),
                [
                    ((root, 0.0, 0.0, 100.0, 100.0, 0.0), None),
                    ((clip, 0.0, 0.0, 10.0, 10.0, 0.0), None),
                    (
                        (target, 10.0, 0.0, 10.0, 10.0, 0.0),
                        Some(root_clip_edge_contact_metadata(clip))
                    ),
                ],
            )
            .is_ok(),
        "layout metrics must accept root clip metadata"
    );
}

fn root_clip_edge_contact_metadata(clip: u64) -> String {
    format!(
        r#"{{"positioning":"in-flow","viewportEscape":false,"clips":[{{"owner":{clip},"x":0,"y":0,"width":10,"height":10,"activeAxes":[true,true]}}],"fragments":[]}}"#
    )
}

fn root_clip_edge_contact_source() -> &'static str {
    r#"<div id="root"><div id="clip"><div id="target">target</div></div></div><script>
        const root = document.getElementById("root"); const target = document.getElementById("target");
        new IntersectionObserver((entries) => { entries[0].target.setAttribute("data-intersection", `${entries[0].isIntersecting}:${entries[0].intersectionRatio}`); }, { root }).observe(target);
    </script>"#
}

fn observer_geometry_boxes(
    session: &mut super::super::super::StaticHtmlRuntimeSession,
) -> Result<[LayoutMetric; TARGET_COUNT], HtmlRuntimeError> {
    Ok([
        (
            node_id(session, "touching")?,
            0.0,
            100.0,
            TOUCHING_WIDTH,
            TOUCHING_WIDTH,
            0.0,
        ),
        (
            node_id(session, "zero")?,
            ZERO_ORIGIN,
            ZERO_ORIGIN,
            0.0,
            0.0,
            0.0,
        ),
        (
            node_id(session, "separated")?,
            SEPARATED_X,
            ZERO_ORIGIN,
            0.0,
            0.0,
            0.0,
        ),
    ])
}

fn node_id(
    session: &mut super::super::super::StaticHtmlRuntimeSession,
    id: &str,
) -> Result<u64, HtmlRuntimeError> {
    session
        .node_for_element_id(id)
        .map(|node| node.0)
        .ok_or_else(|| HtmlRuntimeError::DomBridge(format!("missing test node #{id}")))
}

#[test]
fn node_id_reports_a_missing_test_fixture() {
    let mut session = start("<p>content</p>");
    assert!(matches!(
        node_id(&mut session, "missing"),
        Err(HtmlRuntimeError::DomBridge(message)) if message == "missing test node #missing"
    ));
}
