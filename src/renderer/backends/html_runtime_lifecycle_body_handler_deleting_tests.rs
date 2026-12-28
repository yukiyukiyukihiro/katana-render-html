use super::*;

#[test]
fn deleting_window_load_handler_preserves_it_and_keeps_prototype_scoped() -> TestResult {
    let output = render(
        r#"<p id=status>unchanged</p><script>
const status = document.getElementById('status');
let visibleAfterDelete = false;
const handler = () => {
  const windowChainPreserved = Object.prototype.isPrototypeOf(window);
  const ordinary = {};
  status.textContent = `window-load:${visibleAfterDelete}:${windowChainPreserved}:${!('onload' in ordinary)}:${!Object.prototype.hasOwnProperty.call(Object.prototype, 'onload')}`;
};
window.onload = handler;
delete window.onload;
visibleAfterDelete = window.onload === undefined;
</script>"#,
    )?;

    assert!(
        output.contains(">window-load:true:true:true:true</p>"),
        "{output}"
    );
    Ok(())
}

#[test]
fn window_load_expando_after_native_accessor_deletion_is_not_dispatched() -> TestResult {
    let output = render(
        r#"<p id=status>unchanged</p><script>
const status = document.getElementById('status');
delete window.onload;
window.onload = () => { status.textContent = 'expando'; };
</script>"#,
    )?;

    assert!(output.contains(">unchanged</p>"), "{output}");
    assert!(!output.contains(">expando</p>"), "{output}");
    Ok(())
}

#[test]
fn deleting_a_window_load_shadow_restores_the_assigned_handler() -> TestResult {
    let output = render(
        r#"<p id=status>unchanged</p><script>
const status = document.getElementById('status');
window.onload = () => { status.textContent = 'assigned'; };
Object.defineProperty(window, 'onload', { configurable: true, value: () => { status.textContent = 'shadow'; } });
delete window.onload;
</script>"#,
    )?;

    assert!(output.contains(">assigned</p>"), "{output}");
    assert!(!output.contains(">shadow</p>"), "{output}");
    Ok(())
}

#[test]
fn deleting_a_cleared_window_load_shadow_does_not_restore_the_handler() -> TestResult {
    let output = render(
        r#"<p id=status>unchanged</p><script>
const status = document.getElementById('status');
window.onload = () => { status.textContent = 'assigned'; };
window.onload = null;
Object.defineProperty(window, 'onload', { configurable: true, value: () => { status.textContent = 'shadow'; } });
delete window.onload;
</script>"#,
    )?;

    assert!(output.contains(">unchanged</p>"), "{output}");
    assert!(!output.contains(">assigned</p>"), "{output}");
    assert!(!output.contains(">shadow</p>"), "{output}");
    Ok(())
}

#[test]
fn deleting_lifecycle_handler_preserves_the_assigned_handler() -> TestResult {
    let output = render(
        r#"<p id=status>unchanged</p><iframe id=frame data-krr-local-frame onload="document.getElementById('status').textContent = 'inline'"></iframe><script>
const frame = document.getElementById('frame');
frame.onload = () => { document.getElementById('status').textContent = 'assigned'; };
delete frame.onload;
</script>"#,
    )?;

    assert!(output.contains(">assigned</p>"), "{output}");
    assert!(!output.contains(">inline</p>"), "{output}");
    Ok(())
}

#[test]
fn element_load_shadow_without_an_assigned_handler_is_not_dispatched() -> TestResult {
    let output = render(
        r#"<p id=status>unchanged</p><iframe id=frame data-krr-local-frame></iframe><script>
const status = document.getElementById('status');
const frame = document.getElementById('frame');
Object.defineProperty(frame, 'onload', { configurable: true, value: () => { status.textContent = 'shadow'; } });
</script>"#,
    )?;

    assert!(output.contains(">unchanged</p>"), "{output}");
    assert!(!output.contains(">shadow</p>"), "{output}");
    Ok(())
}

#[test]
fn deleting_a_lifecycle_shadow_restores_the_assigned_handler() -> TestResult {
    let output = render(
        r#"<p id=status>unchanged</p><iframe id=frame data-krr-local-frame onload="document.getElementById('status').textContent = 'inline'"></iframe><script>
const frame = document.getElementById('frame');
frame.onload = () => { document.getElementById('status').textContent = 'assigned'; };
Object.defineProperty(frame, 'onload', { configurable: true, value: () => { document.getElementById('status').textContent = 'shadow'; } });
delete frame.onload;
</script>"#,
    )?;

    assert!(output.contains(">assigned</p>"), "{output}");
    assert!(!output.contains(">inline</p>"), "{output}");
    assert!(!output.contains(">shadow</p>"), "{output}");
    Ok(())
}

#[test]
fn deleting_a_lifecycle_shadow_does_not_restore_a_cleared_inline_handler() -> TestResult {
    let output = render(
        r#"<p id=status>unchanged</p><iframe id=frame data-krr-local-frame onload="document.getElementById('status').textContent = 'inline'"></iframe><script>
const frame = document.getElementById('frame');
frame.onload = null;
Object.defineProperty(frame, 'onload', { configurable: true, value: () => { document.getElementById('status').textContent = 'shadow'; } });
delete frame.onload;
</script>"#,
    )?;

    assert!(output.contains(">unchanged</p>"), "{output}");
    assert!(!output.contains(">inline</p>"), "{output}");
    assert!(!output.contains(">shadow</p>"), "{output}");
    Ok(())
}
