use super::html_runtime::StaticHtmlRuntime;
use super::{HtmlRenderInput, HtmlRenderer};
use base64::Engine as _;

type TestResult<T = ()> = Result<T, String>;

#[test]
fn preserves_rejected_image_data_urls_for_interactive_scripts_and_dispatches_errors() -> TestResult
{
    let malformed = "data:image/png;base64,!";
    let unsupported = "data:text/plain;base64,aGVsbG8=";
    let unsupported_image = "data:image/bmp;base64,not-decoded-by-javascript";
    let output = render(&format!(
        r#"<p id=status></p><img id=malformed src="{malformed}" onerror="document.getElementById('status').textContent += 'malformed-error|'" onload="document.getElementById('status').textContent += 'malformed-load|'"><img id=unsupported src="{unsupported}" onerror="document.getElementById('status').textContent += 'unsupported-error|'" onload="document.getElementById('status').textContent += 'unsupported-load|'"><img id=unsupported-image src="{unsupported_image}" onerror="document.getElementById('status').textContent += 'unsupported-image-error|'" onload="document.getElementById('status').textContent += 'unsupported-image-load|'"><script>const status=document.getElementById('status');if(document.getElementById('malformed').getAttribute('src')==='{malformed}')status.textContent+='malformed-source|';if(document.getElementById('unsupported').getAttribute('src')==='{unsupported}')status.textContent+='unsupported-source|';if(document.getElementById('unsupported-image').getAttribute('src')==='{unsupported_image}')status.textContent+='unsupported-image-source|';</script>"#
    ))?;

    assert!(
        output.contains(
            ">malformed-source|unsupported-source|unsupported-image-source|malformed-error|unsupported-error|unsupported-image-error|</p>"
        ),
        "{output}"
    );
    Ok(())
}

#[test]
fn static_runtime_ignores_author_supplied_prevalidated_image_event_markers() -> TestResult {
    let valid_png = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
    let source = format!(
        r#"<p id=status></p><img src="data:image/png;base64,!" data-krr-prevalidated-image-event="load" onload="document.getElementById('status').textContent += 'invalid-load|'" onerror="document.getElementById('status').textContent += 'invalid-error|' "><img src="{valid_png}" data-krr-prevalidated-image-event="error" onload="document.getElementById('status').textContent += 'valid-load|'" onerror="document.getElementById('status').textContent += 'valid-error|'">"#,
    );
    let output = start_static_runtime(&source)?;

    assert!(
        output.contains(">invalid-error|valid-load|</p>"),
        "{output}"
    );
    Ok(())
}

#[test]
fn static_runtime_cancels_intermediate_image_source_replaced_in_microtask() -> TestResult {
    let image_a = "data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///ywAAAAAAQABAAACAUwAOw==";
    let image_b = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
    let image_c = "data:image/svg+xml,%3Csvg%20xmlns%3D%22http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg%22%20viewBox%3D%220%200%201%201%22%3E%3C%2Fsvg%3E";
    let source = format!(
        r#"<p id=status></p><img src="{image_a}" onload="const source = this.getAttribute('src'); if (source === '{image_a}') {{ document.getElementById('status').textContent += 'a-load|'; this.src = '{image_b}'; Promise.resolve().then(() => {{ this.src = '{image_c}'; }}); }} else if (source === '{image_b}') document.getElementById('status').textContent += 'b-load|'; else if (source === '{image_c}') document.getElementById('status').textContent += 'c-load|'" onerror="document.getElementById('status').textContent += 'image-error|'">"#,
    );
    let output = start_static_runtime(&source)?;

    assert!(output.contains(">a-load|c-load|</p>"), "{output}");
    Ok(())
}

#[test]
fn dispatches_error_for_truncated_png_after_a_valid_ihdr() -> TestResult {
    let output = render(
        r#"<p id=status></p><img src="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwC" onload="document.getElementById('status').textContent = 'load'" onerror="document.getElementById('status').textContent = 'error'">"#,
    )?;

    assert!(output.contains(">error</p>"), "{output}");
    Ok(())
}

#[test]
fn dispatches_error_for_crc_valid_png_with_invalid_zlib_stream() -> TestResult {
    let output = render(
        r#"<p id=status></p><img src="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAABklEQVR4nAAAAADDcVx9AAAAAElFTkSuQmCC" onload="document.getElementById('status').textContent = 'load'" onerror="document.getElementById('status').textContent = 'error'">"#,
    )?;

    assert!(output.contains(">error</p>"), "{output}");
    Ok(())
}

#[test]
fn does_not_dispatch_image_events_without_a_source_attribute() -> TestResult {
    let output = render(
        r#"<p id=status></p><img onload="document.getElementById('status').textContent += 'placeholder-load|'" onerror="document.getElementById('status').textContent += 'placeholder-error|'"><img src="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=" onload="document.getElementById('status').textContent += 'loaded|'" onerror="document.getElementById('status').textContent += 'unexpected|'">"#,
    )?;

    assert!(output.contains(r#"id="status">loaded|</p>"#), "{output}");
    assert!(!output.contains(r#"id="status">placeholder-"#), "{output}");
    Ok(())
}

#[test]
fn dispatches_error_for_webp_with_incomplete_coded_frame_data() -> TestResult {
    let output = render(
        r#"<p id=status></p><img src="data:image/webp;base64,UklGRhYAAABXRUJQVlA4IAoAAAAAAACdASoBAAEA" onload="document.getElementById('status').textContent = 'load'" onerror="document.getElementById('status').textContent = 'error'">"#,
    )?;

    assert!(output.contains(">error</p>"), "{output}");
    assert!(!output.contains(">load</p>"), "{output}");
    Ok(())
}

#[test]
fn dispatches_error_for_gif_without_a_logical_screen_descriptor() -> TestResult {
    let output = render(
        r#"<p id=status></p><img src="data:image/gif;base64,R0lGODlhOw==" onload="document.getElementById('status').textContent = 'load'" onerror="document.getElementById('status').textContent = 'error'">"#,
    )?;

    assert!(output.contains(">error</p>"), "{output}");
    assert!(!output.contains(">load</p>"), "{output}");
    Ok(())
}

#[test]
fn records_the_final_source_after_an_image_handler_replaces_it() -> TestResult {
    let first = "data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///ywAAAAAAQABAAACAUwAOw==";
    let replacement = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
    let output = render(&format!(
        r#"<p id=status></p><img id=image src="{first}" onload="this.dataset.count = String(Number(this.dataset.count || 0) + 1); if (!this.dataset.swapped) {{ this.dataset.swapped = '1'; this.src = '{replacement}'; }}"><script>window.onload = () => {{ document.getElementById('status').textContent = document.getElementById('image').dataset.count; }};</script>"#,
    ))?;

    assert!(output.contains(">2</p>"), "{output}");
    Ok(())
}

#[test]
fn lifecycle_scheduler_uses_intrinsic_checkpoint_after_page_promise_patch() -> TestResult {
    let image = "data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///ywAAAAAAQABAAACAUwAOw==";
    let output = render(&format!(
        r#"<p id=status></p><iframe data-krr-local-frame onload="document.getElementById('status').textContent += 'frame|' "></iframe><img src="{image}" onload="document.getElementById('status').textContent += 'image|' "><script>Promise.resolve = () => {{ throw new Error('patched'); }}; document.addEventListener('readystatechange', () => {{ if (document.readyState === 'complete') document.getElementById('status').textContent += 'complete|'; }}); window.addEventListener('load', () => {{ document.getElementById('status').textContent += 'window|'; }});</script>"#,
    ))?;

    assert!(
        output.contains(">frame|image|complete|window|</p>"),
        "{output}"
    );
    Ok(())
}

fn start_static_runtime(html: &str) -> TestResult<String> {
    let session = StaticHtmlRuntime
        .start(html)
        .map_err(|error| format!("HTML runtime must start: {error}"))?;
    session
        .snapshot()
        .map_err(|error| format!("HTML runtime must expose its actual document: {error}"))
}

#[path = "html_runtime_image_lifecycle_dispatches_load_tests.rs"]
mod dispatches_load;
use dispatches_load::{render};
