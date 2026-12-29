use katana_render_runtime::{
    HtmlArtifactError, HtmlArtifactProvenance, HtmlArtifactStore, HtmlBrowserInput,
    HtmlBrowserSource, HtmlBrowserViewport, HtmlFrameArtifact, HtmlRuntime,
};
use std::{
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

const PUBLIC_LAYOUT_HTML: &str = r#"<!doctype html>
<html>
<head>
  <style>
    body { margin: 8px; font: 16px Arial, sans-serif; }
    .flex { display: flex; gap: 8px; }
    .grid { display: grid; grid-template-columns: 1fr 1fr; gap: 4px; }
    .cell { border: 1px solid #246; padding: 4px; background: #def; }
    table { border-collapse: collapse; margin-top: 8px; }
    td { border: 1px solid #642; padding: 3px; }
    input { width: 120px; }
    .spacer { height: 1100px; background: linear-gradient(#fff, #eef); }
  </style>
</head>
<body>
  <a id="next" href="/linked.html">Open linked document</a>
  <div class="flex"><div class="cell">Flex A</div><div class="cell">Flex B</div></div>
  <div class="grid"><div class="cell">Grid A</div><div class="cell">Grid B</div></div>
  <table><tr><td>Row one</td><td><input aria-label="value"></td></tr></table>
  <div class="spacer"></div>
</body>
</html>"#;

fn source() -> Result<HtmlBrowserSource, Box<dyn std::error::Error>> {
    Ok(HtmlBrowserSource::new(
        PUBLIC_LAYOUT_HTML,
        "https://example.test/public-layout.html",
    )?)
}

fn viewport() -> Result<HtmlBrowserViewport, Box<dyn std::error::Error>> {
    Ok(HtmlBrowserViewport::new(240, 160, 1.0)?)
}

fn contains_rgb(frame: &katana_render_runtime::HtmlBrowserFrame, rgb: [u8; 3]) -> bool {
    frame
        .pixels
        .as_chunks::<4>()
        .0
        .iter()
        .any(|pixel| pixel[..3] == rgb)
}

fn full_frame_similarity(left: &[u8], right: &[u8]) -> f64 {
    assert_eq!(left.len(), right.len());
    assert!(!left.is_empty());
    let (absolute, squared) = left.iter().zip(right).fold((0.0, 0.0), |(a, q), (l, r)| {
        let difference = f64::from(*l) - f64::from(*r);
        (a + difference.abs(), q + difference * difference)
    });
    let count = left.len() as f64;
    let mae = absolute / count / 255.0;
    let rmse = (squared / count).sqrt() / 255.0;
    (1.0 - mae).min(1.0 - rmse)
}

#[path = "html_public_layout_table_tests.rs"]
mod table;

#[test]
fn public_dom_serialization_drives_a_visible_script_update()
-> Result<(), Box<dyn std::error::Error>> {
    let source = HtmlBrowserSource::new(
        r#"<body style="margin:0"><div id="target" data-proof="yes"><span>serialized</span></div><div id="status" style="width:120px;height:32px;background:#ff0000"></div><script>
const target = document.getElementById('target');
const outer = target.outerHTML;
const inner = target.innerHTML;
const status = document.getElementById('status');
if (outer.includes('data-proof="yes"') && outer.includes('<span>serialized</span>') && inner === '<span>serialized</span>') {
  target.innerHTML = '<i id="adjacent">middle</i>';
  const adjacent = document.getElementById('adjacent');
  for (const [position, text] of [['beforebegin', '<'], ['afterbegin', 'A'], ['beforeend', 'B'], ['afterend', '>']]) adjacent.insertAdjacentText(position, text);
  const roundtrip = target.innerHTML === '&lt;<i id="adjacent">AmiddleB</i>&gt;';
  status.insertAdjacentHTML('beforeend', '<strong> roundtrip</strong>');
  if (roundtrip && status.innerHTML === '<strong> roundtrip</strong>') status.style.backgroundColor = '#00ff00';
}
</script>"#,
        "https://example.test/dom-serialization.html",
    )?;
    let session = HtmlRuntime.open(source, viewport()?)?;
    let frame = session.latest_frame().ok_or("serialized frame missing")?;
    assert!(contains_rgb(frame, [0, 255, 0]));
    Ok(())
}

#[path = "html_public_layout_box_model_tests.rs"]
mod box_model;

fn assert_initial_layout(
    session: &katana_render_runtime::HtmlBrowserSession,
) -> Result<(), Box<dyn std::error::Error>> {
    let initial = session
        .latest_frame()
        .ok_or("public session must expose an initial frame")?;
    assert_eq!(initial.viewport, viewport()?);
    assert_eq!(initial.pixels.len(), 240 * 160 * 4);
    assert!(contains_rgb(initial, [0xdd, 0xee, 0xff]));
    assert!(contains_rgb(initial, [0x22, 0x44, 0x66]));
    assert!(initial.content_height > initial.viewport.height as f32);
    assert_eq!(initial.scroll_y, 0.0);
    Ok(())
}

fn assert_link_navigation(
    session: &mut katana_render_runtime::HtmlBrowserSession,
) -> Result<(), Box<dyn std::error::Error>> {
    session.dispatch_input(HtmlBrowserInput::PointerDown {
        x: 12.0,
        y: 12.0,
        button: 0,
    })?;
    session.dispatch_input(HtmlBrowserInput::PointerUp {
        x: 12.0,
        y: 12.0,
        button: 0,
    })?;
    let navigation = session
        .take_navigation()
        .ok_or("clicking the visible link must emit navigation")?;
    assert_eq!(navigation.url.as_str(), "https://example.test/linked.html");
    Ok(())
}

#[test]
fn public_runtime_renders_layout_scrolls_and_navigates() -> Result<(), Box<dyn std::error::Error>> {
    let mut session = HtmlRuntime.open(source()?, viewport()?)?;
    assert_initial_layout(&session)?;
    assert_link_navigation(&mut session)?;
    let mut session = HtmlRuntime.open(source()?, viewport()?)?;
    session.dispatch_input(HtmlBrowserInput::Scroll {
        delta_x: 0.0,
        delta_y: 10_000.0,
    })?;
    let scrolled = session
        .latest_frame()
        .ok_or("scrolling must retain a frame")?;
    let max_scroll = (scrolled.content_height - scrolled.viewport.height as f32).max(0.0);
    assert!(scrolled.scroll_y > 0.0);
    assert!((scrolled.scroll_y - max_scroll).abs() < 0.01);
    assert!(contains_rgb(scrolled, [0xee, 0xee, 0xff]));
    Ok(())
}

#[path = "html_public_layout_artifact_tests.rs"]
mod artifact;
