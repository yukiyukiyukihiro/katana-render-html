use super::super::types::HitTargetKind;
use super::support::{
    TestResult, click_element, click_first_target, frame_contains_rgb, frame_matching_rgb_pixels,
    has_open_details, input_value, start, to_string,
};
use crate::renderer::backends::html_browser::{
    HtmlBrowserError, HtmlBrowserInput, HtmlBrowserOrigin, HtmlBrowserSource, HtmlBrowserViewport,
};

#[path = "interaction_disabled_select.rs"]
mod disabled_select;
#[path = "interaction_svg_current_color.rs"]
mod svg_current_color;

const NO_HORIZONTAL_SCROLL: f32 = 0.0;
const UNIT_SCROLL_DELTA: f32 = 1.0;
const TOC_VIEWPORT_WIDTH: u32 = 1280;
const TOC_VIEWPORT_HEIGHT: u32 = 900;
const TOC_FIRST_Y: f32 = 34.0;
const TOC_SECOND_Y: f32 = 70.0;
const TOC_THIRD_Y: f32 = 106.0;
const STICKY_FRAGMENT_DOCUMENT: &str = r#"<style>
html, body { margin: 0; }
.app { display: flex; align-items: flex-start; }
.sidebar { width: 80px; flex-shrink: 0; height: 100vh; background: #0f172a; position: sticky; top: 0; }
.main { flex: 1; }
.spacer { height: 640px; }
.target { height: 100px; background: #e8c7ff; }
.tail { height: 400px; }
</style>
<div class=app>
  <aside class=sidebar>TOC</aside>
  <main class=main><div class=spacer></div><section id=s15 class=target>Target</section><div class=tail></div></main>
</div>"#;
const BLOCK_STICKY_FRAGMENT_DOCUMENT: &str = r#"<style>
html, body { margin: 0; }
.sidebar { width: 80px; height: 100vh; background: #0f172a; position: sticky; top: 0; }
main { margin-left: 80px; }
.spacer { height: 640px; }
.target { height: 100px; background: #e8c7ff; }
.tail { height: 400px; }
</style>
<aside class=sidebar>TOC</aside>
<main><div class=spacer></div><section id=s15 class=target>Target</section><div class=tail></div></main>"#;
const ANCHOR_HASH_DOCUMENT: &str = "<a id=relative href='guide#part%20one'>Relative</a><a id=absolute href='https://other.test/page#target'>Absolute</a><a id=empty href=''>Empty</a><a id=missing>Missing</a><area id=area href='#map'><div id=plain href='#ignored'></div>";
const ANCHOR_HASH_SCRIPT: &str = "({relative:document.querySelector('#relative').hash,absolute:document.querySelector('#absolute').hash,empty:document.querySelector('#empty').hash,missing:document.querySelector('#missing').hash,area:document.querySelector('#area').hash,plainType:typeof document.querySelector('#plain').hash})";
const NAVIGATION_DOCUMENT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/html/aspects/navigation.html"
));

const REPEATED_SLIDE_DOCUMENT_TEMPLATE: &str = r#"<style>
.slide { display:none; position:absolute; inset:0; width:100vw; height:100vh; }
.slide.active { display:block; }
</style>
<section id=one class="slide active">One<!-- filler --></section>
<section id=two class="slide">Two<!-- filler --></section>
<section id=three class="slide">Three</section>
<section id=four class="slide">Four</section>
<span id=page>1</span>
<script>
var slides = Array.prototype.slice.call(document.querySelectorAll('.slide'));
var index = 0;
function render() {
  slides.forEach(function (slide, position) { slide.classList.toggle('active', position === index); });
  document.getElementById('page').textContent = String(index + 1);
}
slides.forEach(function (slide) {
  slide.addEventListener('click', function (event) {
    if (event.target.closest('.blocked')) return;
    index = Math.min(slides.length - 1, index + 1);
    render();
  });
});
</script>"#;

const SLIDE_DECK_DOCUMENT: &str = r##"<style>
* { box-sizing: border-box; }
html, body { margin: 0; width: 100%; height: 100%; overflow: hidden; }
.deck { position: relative; width: 100vw; height: 100vh; }
.slide { position: absolute; inset: 0; display: none; flex-direction: column; padding: 24px 28px 40px; }
.slide.active { display: flex; }
.cover { background: linear-gradient(155deg, #173382 0%, #2c4ac6 62%, #3952ff 100%); color: #fff; }
.inner { display: flex; flex-direction: column; flex: 1; min-height: 0; justify-content: center; }
h1 { font-size: clamp(20px, 8vw, 32px); line-height: 1.2; }
.success { background: #35a853; width: 120px; height: 60px; }
.nav { position: fixed; left: 0; right: 0; bottom: 0; height: 32px; background: #fff; display: flex; }
</style>
<div class="deck">
  <section id="first" class="slide cover active"><div class="inner"><h1>First<br>slide</h1></div></section>
  <section id="second" class="slide"><div class="success">Second slide</div></section>
</div>
<div class="nav"><button id="prev">Prev</button><span id="page">1</span></div>
<script>
var slides = Array.prototype.slice.call(document.querySelectorAll('.slide'));
var index = 0;
function renderSlide() {
  slides.forEach(function (slide, position) { slide.classList.toggle('active', position === index); });
  document.getElementById('page').textContent = String(index + 1);
}
function go(next) { index = Math.max(0, Math.min(slides.length - 1, next)); renderSlide(); }
document.getElementById('prev').addEventListener('click', function (event) { event.stopPropagation(); go(index - 1); });
document.addEventListener('keydown', function (event) { if (event.key === 'ArrowRight') go(index + 1); });
slides.forEach(function (slide) {
  slide.addEventListener('click', function (event) {
    if (event.target.closest('.no-advance')) return;
    go(index + 1);
  });
});
renderSlide();
</script>"##;

#[test]
#[ignore = "requires KATANA_HTML_FIXTURE to point to the supplied desktop HTML"]
fn external_fragment_keeps_sticky_sidebar_in_the_viewport() -> TestResult {
    let path = std::env::var("KATANA_HTML_FIXTURE").map_err(to_string)?;
    let html = std::fs::read_to_string(&path).map_err(to_string)?;
    let mut origin = url::Url::from_file_path(&path)
        .map_err(|()| format!("fixture path cannot be converted to a file URL: {path}"))?;
    origin.set_fragment(Some("s15"));
    let session = large_sticky_session(&html, origin.as_str())?;
    let frame = session
        .latest_frame()
        .ok_or("missing external sticky frame")?;
    let sidebar_pixels = frame_matching_rgb_pixels(frame, [15, 23, 42]);
    assert!(
        sidebar_pixels >= 100_000,
        "external sticky sidebar disappeared after fragment scroll: scroll_y={}, sidebar_pixels={sidebar_pixels}",
        session.scroll_geometry.scroll_y
    );
    Ok(())
}

type TargetCoordinates = (f32, f32);
type MismatchTargetCoordinates = (TargetCoordinates, TargetCoordinates);

#[path = "interaction_blank_dispatch.rs"]
mod blank_dispatch;
use blank_dispatch::{assert_click_miss_and_mismatch, dispatch_inputs};

#[path = "interaction_toc_anchor.rs"]
mod toc_anchor;

#[path = "interaction_input_passive.rs"]
mod input_passive;

#[path = "interaction_input_event.rs"]
mod input_event;
use input_event::focus_event_session;

#[path = "interaction_document_fragment.rs"]
mod document_fragment;

#[path = "interaction_fragment_preserves.rs"]
mod fragment_preserves;

#[path = "interaction_fragment_navigation.rs"]
mod fragment_navigation;
use fragment_navigation::fragment_document;

#[path = "interaction_link_click.rs"]
mod link_click;

#[path = "interaction_pointer_move.rs"]
mod pointer_move;

#[path = "interaction_host_click.rs"]
mod host_click;

#[path = "interaction_click_button.rs"]
mod click_button;

#[path = "interaction_slide_surface.rs"]
mod slide_surface;

#[path = "interaction_sticky_sidebar.rs"]
mod sticky_sidebar;
use sticky_sidebar::large_sticky_session;

#[path = "interaction_coordinates_high.rs"]
mod coordinates_high;
use coordinates_high::mismatch_target_coordinates;
