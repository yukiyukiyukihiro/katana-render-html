use super::support::{
    LocalFixture, TestResult, assert_frame_contains, to_string, viewport, warning_count,
};
use crate::renderer::backends::html_browser::HTML_BROWSER_MAX_SOURCE_BYTES;
use crate::renderer::backends::html_document::HtmlDocument;
use crate::renderer::backends::html_runtime::StaticHtmlRuntime;
use crate::renderer::backends::html_subresources::HtmlSubresourceLoader;
use crate::renderer::backends::html_subresources::iframe::required_html_root;
use crate::renderer::backends::{HtmlBrowserSource, HtmlRuntime};
use markup5ever_rcdom::RcDom;
use std::net::TcpListener;

const SLIDE_SOURCE: &str = r#"<style>
html, body { margin: 0; }
#btn-next { width: 160px; height: 100px; background: #ef4444; }
</style>
<button id=btn-next>Waiting</button>
<script>
document.getElementById('btn-next').addEventListener('click', function () {
  this.textContent = 'Loaded';
  this.style.backgroundColor = '#35a853';
});
</script>"#;

const SLIDE_WRAPPER: &str = r#"<style>html, body, iframe { width: 100%; height: 100%; margin: 0; border: 0; }</style>
<iframe id=deck src=source.html><span>Fallback must be replaced</span></iframe>
<script>
document.getElementById('deck').addEventListener('load', function () {
  const requested = Number(new URLSearchParams(location.search).get('slide') || '1');
  const next = this.contentDocument.getElementById('btn-next');
  for (let index = 1; index < requested; index += 1) next.click();
});
</script>"#;

#[test]
fn iframe_scripts_do_not_shift_parent_body_onload_parser_position() -> TestResult {
    let fixture = LocalFixture::new()?;
    std::fs::write(
        fixture.root.join("frame.html"),
        r#"<script>window.onload = () => { document.getElementById('status').textContent = 'frame'; };</script>"#,
    )
    .map_err(to_string)?;
    let source = fixture.source(
        r#"<p id=status>initial</p><iframe src=frame.html></iframe><script>window.onload = () => { document.getElementById('status').textContent = 'first'; };</script><body onload="document.getElementById('status').textContent = 'second'">"#,
    )?;
    let session = StaticHtmlRuntime
        .start_interactive(&source)
        .map_err(to_string)?;
    let snapshot = session.snapshot().map_err(to_string)?;

    assert!(
        snapshot.contains(r#"<p id="status">second</p>"#),
        "{snapshot}"
    );
    Ok(())
}

#[test]
fn later_duplicate_body_onload_replays_after_foster_parented_iframe_scripts() -> TestResult {
    let fixture = LocalFixture::new()?;
    std::fs::write(
        fixture.root.join("frame.html"),
        "<script>document.body.removeAttribute('onload'); document.getElementById('status').textContent += 'frame|';</script>",
    )
    .map_err(to_string)?;
    let source = fixture.source(
        r#"<body onload="document.getElementById('status').textContent += 'first'"><p id=status></p><template><iframe src=ignored.html></iframe></template><table><iframe src=frame.html></iframe><body onload="document.getElementById('status').textContent += 'second'"><script>document.getElementById('status').textContent += 'parent|';</script></table>"#,
    )?;
    let snapshot = StaticHtmlRuntime
        .start_interactive(&source)
        .and_then(|session| session.snapshot())
        .map_err(to_string)?;

    assert!(
        snapshot.contains(r#"<p id="status">frame|parent|second</p>"#),
        "{snapshot}"
    );
    Ok(())
}

#[test]
fn iframe_after_table_select_transition_executes_before_parent_script_and_load() -> TestResult {
    let fixture = LocalFixture::new()?;
    std::fs::write(
        fixture.root.join("frame.html"),
        r#"<script>document.getElementById('status').textContent += 'frame|';</script>"#,
    )
    .map_err(to_string)?;
    let source = fixture.source(
        r#"<p id=status></p><table><select><tr><td><iframe id=real src=frame.html></iframe></td></tr></table><script>document.getElementById('status').textContent += 'after|';</script><body onload="document.getElementById('status').textContent += 'load|'">"#,
    )?;
    let mut document = HtmlDocument::parse(&source.raw_html);
    assert!(document.get_element_by_id("real").is_some());
    let resources = HtmlSubresourceLoader::new(&source).load(&mut document);
    assert!(
        resources
            .scripts
            .iter()
            .any(|script| script.source().contains("'frame|'"))
    );
    let session = StaticHtmlRuntime
        .start_interactive(&source)
        .map_err(to_string)?;
    let snapshot = session.snapshot().map_err(to_string)?;

    assert!(
        snapshot.contains(r#"<p id="status">frame|after|load|</p>"#),
        "{snapshot}"
    );
    Ok(())
}

fn write_cycle_fixtures(fixture: &LocalFixture) -> TestResult {
    std::fs::write(
        fixture.root.join("cycle.html"),
        "<iframe src=cycle.html></iframe><div style='width:40px;height:40px;background:#35a853'>Cycle</div>",
    )
    .map_err(to_string)?;
    std::fs::write(
        fixture.root.join("shared.html"),
        "<div style='width:40px;height:40px;background:#3182ce'>Shared</div>",
    )
    .map_err(to_string)?;
    Ok(())
}

#[path = "iframe_local_load.rs"]
mod local_load;

#[path = "iframe_diagnostic_local.rs"]
mod diagnostic_local;
