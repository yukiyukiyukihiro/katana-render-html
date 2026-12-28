use crate::renderer::backends::html_browser::{HtmlBrowserSource, HtmlBrowserViewport};
use crate::renderer::backends::html_interactive::HtmlInteractiveSession;
use crate::renderer::backends::html_interactive::tests::support::element_box;

const VIEWPORT_WIDTH: u32 = 320;
const VIEWPORT_HEIGHT: u32 = 240;

const INLINE_SPAN_DOCUMENT: &str = r#"<style>
html, body { margin: 0; }
#parent { width: 200px; font: 10px/10px sans-serif; }
#target { margin: 0 5%; }
</style><div id=parent><span id=target>A</span></div>"#;

const INLINE_BLOCK_DOCUMENT: &str = r#"<style>
html, body { margin: 0; }
#parent { width: 200px; font-size: 0; line-height: 0; }
#target { display: inline-block; width: 20px; height: 10px; margin: 5% 12px; background: #123456; }
</style><div id=parent><span id=target></span></div>"#;

const FLOAT_DOCUMENT: &str = r#"<style>
html, body { margin: 0; }
#parent { display: flow-root; width: 200px; }
#target { float: left; width: 20px; height: 10px; margin: 5% 12px; background: #123456; }
#clear { clear: both; height: 1px; }
</style><div id=parent><div id=target></div><div id=clear></div></div>"#;

const RESIZABLE_INLINE_BLOCK_DOCUMENT: &str = r#"<style>
html, body { margin: 0; }
#parent { width: 50%; font-size: 0; line-height: 0; }
#target { display: inline-block; width: 20px; height: 10px; margin: 5% 12px; background: #123456; }
</style><div id=parent><span id=target></span></div>"#;

const FLOAT_CLEAR_DOCUMENT: &str = r#"<style>
html, body { margin: 0; }
#parent { display: flow-root; width: 200px; }
#first, #second { float: left; width: 20px; height: 10px; background: #123456; }
#second { clear: left; }
#after { clear: both; height: 1px; }
</style><div id=parent><div id=first></div><div id=second></div><div id=after></div></div>"#;

const NON_FLOW_CLEAR_DOCUMENT: &str = r#"<style>
html, body { margin: 0; }
#parent { display: flow-root; width: 200px; }
#float { float: left; width: 20px; height: 10px; background: #123456; }
#hidden { display: none; clear: both; }
#absolute { position: absolute; clear: both; height: 5px; }
#after { clear: both; height: 1px; }
</style><div id=parent><div id=float></div><div id=hidden></div><div id=absolute></div><div id=after></div></div>"#;

const REVERT_CLEAR_DOCUMENT: &str = r#"<style>
html, body { margin: 0; }
#parent { display: flow-root; width: 200px; }
#float { float: left; width: 20px; height: 10px; background: #123456; }
#stylesheet { clear: both; clear: revert; height: 1px; }
#after { clear: both; height: 1px; }
</style><div id=parent><div id=float></div><div id=stylesheet></div><div id=inline style="clear:both;clear:revert-layer;height:1px"></div><div id=after></div></div>"#;

const FLOAT_CLEAR_TEXT_DOCUMENT: &str = r#"<style>
html, body { margin: 0; }
#parent { display: flow-root; width: 200px; }
#first { float: left; width: 20px; height: 40px; background: #123456; }
#second { float: left; clear: left; width: 20px; height: 10px; background: #123456; }
</style><div id=parent><div id=first></div><span id=a>A</span><div id=second></div><span id=b>B</span></div>"#;

const FLOW_ROOT_FLOAT_HEIGHT_DOCUMENT: &str = r#"<style>
html, body { margin: 0; }
#parent { display: flow-root; width: 200px; }
#first { float: left; width: 20px; height: 40px; background: #123456; }
#second { float: left; clear: left; width: 20px; height: 10px; background: #123456; }
#after { height: 1px; background: #654321; }
</style><div id=parent><div id=first></div><div id=second></div></div><div id=after></div>"#;

#[path = "layout_inline_percentage_margin_float_clear_tests.rs"]
mod float_clear;
