use super::super::html_css_selector::CssSelector;
use super::super::html_dom_helpers::attribute_value;
use super::{HtmlDocument, form, selector};
use html5ever::QualName;
use markup5ever_rcdom::{Handle, NodeData};

fn dom_tag_name(name: &QualName) -> String {
    let local: &str = name.local.as_ref();
    if form::is_html_element(name) {
        local.to_ascii_uppercase()
    } else {
        local.to_owned()
    }
}

impl HtmlDocument {
    pub(crate) fn anchor_href_attribute(
        &self,
        node_id: u64,
    ) -> Result<Option<Option<String>>, String> {
        let node = self.node(node_id)?;
        let NodeData::Element { name, attrs, .. } = &node.data else {
            return Err("tagName target is not an element".to_string());
        };
        if !matches!(dom_tag_name(name).as_str(), "A" | "AREA") {
            return Ok(None);
        }
        Ok(Some(
            attribute_value(&attrs.borrow(), "href").map(ToOwned::to_owned),
        ))
    }

    pub(crate) fn tag_name(&self, node_id: u64) -> Result<String, String> {
        let node = self.node(node_id)?;
        match &node.data {
            NodeData::Element { name, .. } => Ok(dom_tag_name(name)),
            _ => Err("tagName target is not an element".to_string()),
        }
    }

    pub(crate) fn hidden_property(&self, node_id: u64) -> Result<Option<bool>, String> {
        let node = self.node(node_id)?;
        let NodeData::Element { name, attrs, .. } = &node.data else {
            return Err("hidden target is not an element".to_string());
        };
        if !form::is_html_element(name) {
            return Ok(None);
        }
        Ok(Some(attrs.borrow().iter().any(|attribute| {
            attribute.name.local.as_str() == "hidden"
        })))
    }

    pub(crate) fn is_connected(&self, node_id: u64) -> bool {
        let Some(mut node) = self.nodes.get(&node_id).cloned() else {
            return false;
        };
        loop {
            if std::rc::Rc::ptr_eq(&node, &self.document) {
                return true;
            }
            let parent = node.parent.take();
            node.parent.set(parent.clone());
            let Some(parent) = parent.and_then(|parent| parent.upgrade()) else {
                return false;
            };
            node = parent;
        }
    }

    pub(in crate::renderer::backends) fn resource_element_presence(&self) -> (bool, bool) {
        fn visit(node: &Handle, images: &mut bool, frames: &mut bool) {
            if let NodeData::Element { name, .. } = &node.data {
                match name.local.as_ref() {
                    "img" => *images = true,
                    "iframe" => *frames = true,
                    _ => {}
                }
            }
            if *images && *frames {
                return;
            }
            for child in node.children.borrow().iter() {
                visit(child, images, frames);
                if *images && *frames {
                    return;
                }
            }
        }

        let mut images = false;
        let mut frames = false;
        visit(&self.document, &mut images, &mut frames);
        (images, frames)
    }

    pub(crate) fn get_element_by_id(&mut self, id: &str) -> Option<u64> {
        let handle =
            super::super::html_dom_helpers::find_element(&self.document, |tag, attributes| {
                tag == "*"
                    || super::super::html_dom_helpers::attribute_value(attributes, "id") == Some(id)
            })?;
        Some(self.register_subtree(&handle))
    }

    pub(crate) fn query_selector(&mut self, selector: &str) -> Option<u64> {
        let selector = CssSelector::parse(selector)?;
        let handle = selector::find_selector(&self.document, &selector, &[])?;
        Some(self.register_subtree(&handle))
    }

    pub(crate) fn query_selector_all(&mut self, selector: &str) -> Vec<u64> {
        let Some(selector) = CssSelector::parse(selector) else {
            return Vec::new();
        };
        let mut handles = Vec::new();
        selector::collect_selectors(&self.document, &selector, &[], &mut handles);
        handles
            .iter()
            .map(|handle| self.register_subtree(handle))
            .collect()
    }

    pub(crate) fn query_selector_from(
        &mut self,
        node_id: u64,
        selector: &str,
    ) -> Result<Option<u64>, String> {
        let node = self.node(node_id)?;
        let Some(selector) = CssSelector::parse(selector) else {
            return Ok(None);
        };
        Ok(selector::find_descendant_selector(&node, &selector)
            .map(|handle| self.register_subtree(&handle)))
    }

    pub(crate) fn query_selector_all_from(
        &mut self,
        node_id: u64,
        selector: &str,
    ) -> Result<Vec<u64>, String> {
        let node = self.node(node_id)?;
        let Some(selector) = CssSelector::parse(selector) else {
            return Ok(Vec::new());
        };
        let mut handles = Vec::new();
        selector::collect_descendant_selectors(&node, &selector, &mut handles);
        Ok(handles
            .iter()
            .map(|handle| self.register_subtree(handle))
            .collect())
    }
}

#[cfg(test)]
#[path = "html_document_query_tests.rs"]
mod tests;
