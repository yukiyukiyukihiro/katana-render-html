use super::HtmlDomBridgeState;

pub(super) fn with_fixture_element(
    state: &HtmlDomBridgeState,
    id: &str,
    action: impl FnOnce(String),
) {
    let resolved = state.document.borrow_mut().get_element_by_id(id);
    let executed = resolved.map(|node_id| action(node_id.to_string()));
    assert!(executed.is_some(), "fixture element #{id} must be indexed");
}
