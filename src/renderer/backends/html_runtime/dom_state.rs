use self::geometry::HtmlLayoutMetrics;
use super::super::html_document::HtmlDocument;
use super::super::html_subresources::HtmlSubresourceLoader;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
#[cfg(test)]
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

#[path = "dom_state_content_lookup.rs"]
mod content_lookup;
#[path = "dom_state_geometry.rs"]
mod geometry;
#[path = "dom_state_lookup.rs"]
mod lookup;
#[path = "dom_state_lookup_nodes.rs"]
mod lookup_nodes;
#[path = "dom_state_mutation.rs"]
mod mutation;
#[path = "dom_state_request.rs"]
mod request;

pub(super) type LayoutMetric = (u64, f32, f32, f32, f32, f32);
pub(super) type LayoutMetricWithIntersection = (LayoutMetric, Option<String>);

#[cfg(not(test))]
type DomDocument = RefCell<HtmlDocument>;
#[cfg(test)]
type DomDocument = Rc<RefCell<HtmlDocument>>;

pub(super) struct HtmlDomBridgeState {
    pub(super) document: DomDocument,
    pub(super) error: RefCell<Option<String>>,
    layout_metrics: RefCell<HtmlLayoutMetrics>,
    event_targets: RefCell<HashMap<String, HashSet<u64>>>,
    resource_loader: Option<HtmlSubresourceLoader>,
    host_io_active: Arc<AtomicBool>,
}

impl HtmlDomBridgeState {
    pub(super) fn new(document: HtmlDocument) -> Self {
        Self::with_document(document_cell(document), None)
    }

    pub(super) fn new_interactive(
        document: HtmlDocument,
        resource_loader: HtmlSubresourceLoader,
    ) -> Self {
        Self::with_document(document_cell(document), Some(resource_loader))
    }

    #[cfg(test)]
    pub(super) fn with_observed_document(
        document: DomDocument,
        resource_loader: HtmlSubresourceLoader,
    ) -> Self {
        Self::with_document(document, Some(resource_loader))
    }

    fn with_document(
        document: DomDocument,
        resource_loader: Option<HtmlSubresourceLoader>,
    ) -> Self {
        Self {
            document,
            error: RefCell::new(None),
            layout_metrics: RefCell::new(HtmlLayoutMetrics::default()),
            event_targets: RefCell::new(HashMap::new()),
            resource_loader,
            host_io_active: Arc::new(AtomicBool::new(false)),
        }
    }

    pub(super) fn host_io_active(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.host_io_active)
    }
}

fn document_cell(document: HtmlDocument) -> DomDocument {
    let document = RefCell::new(document);
    #[cfg(test)]
    let document = Rc::new(document);
    document
}

pub(super) fn argument(arguments: &[String], index: usize) -> Result<&str, String> {
    arguments
        .get(index)
        .map(String::as_str)
        .ok_or_else(|| format!("missing DOM argument {index}"))
}

pub(super) fn node_id(value: &str) -> Result<u64, String> {
    value
        .parse()
        .map_err(|_| format!("invalid HTML node id: {value}"))
}

#[cfg(test)]
#[path = "dom_state_test_support.rs"]
mod test_support;

#[cfg(test)]
#[path = "dom_state_tests.rs"]
mod tests;
