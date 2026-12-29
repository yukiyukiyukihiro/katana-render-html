use super::{WindowLoadHandlerObserver, element_has_window_load_onload};
use html5ever::{parse_document, tendril::TendrilSink};
use markup5ever_rcdom::RcDom;

fn must_option<T>(value: Option<T>) -> T {
    assert!(value.is_some());
    let mut values = value.into_iter().collect::<Vec<_>>();
    values.remove(0)
}

#[test]
fn observer_returns_false_when_document_has_no_html_element() {
    let dom = RcDom::default();
    let mut observer = WindowLoadHandlerObserver::default();

    assert!(!observer.token_created_or_updated_window_load_handler(&dom.document, "body"));
}

#[test]
fn observer_ignores_tokens_that_cannot_set_window_load_handler() {
    let dom = parse_document(RcDom::default(), Default::default()).one("<body onload='run()'>");
    let mut observer = WindowLoadHandlerObserver::default();

    assert!(!observer.token_created_or_updated_window_load_handler(&dom.document, "div"));
}

#[test]
fn observer_reuses_the_cached_frameset_for_repeated_tokens() {
    let dom = parse_document(RcDom::default(), Default::default())
        .one("<frameset onload='run()'></frameset>");
    let mut observer = WindowLoadHandlerObserver::default();

    assert!(observer.token_created_or_updated_window_load_handler(&dom.document, "frameset"));
    assert!(observer.token_created_or_updated_window_load_handler(&dom.document, "frameset"));
}

#[test]
fn observer_retries_body_lookup_after_template_body_is_ignored() {
    use std::rc::Rc;

    let dom = parse_document(RcDom::default(), Default::default()).one(
        "<head><template><body onload='ignored'></body></template></head><body onload='real'></body>",
    );
    let html = must_option(super::find_html_element(&dom.document));
    let body = must_option(super::find_direct_html_element(&html, "body"));
    let mut observer = WindowLoadHandlerObserver::default();

    html.children
        .borrow_mut()
        .retain(|child| !Rc::ptr_eq(child, &body));
    assert!(!observer.token_created_or_updated_window_load_handler(&dom.document, "body"));

    html.children.borrow_mut().push(body);
    assert!(observer.token_created_or_updated_window_load_handler(&dom.document, "body"));
}

#[test]
fn non_element_nodes_do_not_have_window_load_handlers() {
    let dom = RcDom::default();

    assert!(!element_has_window_load_onload(&dom.document));
}
