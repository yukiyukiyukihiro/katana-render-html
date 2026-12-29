use super::*;
pub(super) fn element(node: &Handle, ns: &str, local: &str) -> Option<Handle> {
    let NodeData::Element { name, attrs, .. } = &node.data else {
        return None;
    };
    if name.ns.as_str() != ns
        || name.local.as_str() != local
        || attrs.borrow().iter().any(|a| {
            matches!(
                a.name.local.as_str(),
                "transform" | "dx" | "dy" | "rotate" | "systemLanguage" | "requiredExtensions"
            ) || (local == "tspan" && !matches!(a.name.local.as_str(), "x" | "y"))
        })
    {
        return None;
    }
    Some(node.clone())
}

pub(super) fn attr(node: &Handle, name: &str) -> Option<String> {
    let NodeData::Element { attrs, .. } = &node.data else {
        return None;
    };
    attribute_value(&attrs.borrow(), name).map(str::to_owned)
}

pub(super) fn style(node: &Handle) -> Option<HashMap<String, String>> {
    let div = element(node, HTML, "div")?;
    let mut result = HashMap::new();
    for d in parse_declarations(&attr(&div, "style")?) {
        if matches!(
            d.name.as_str(),
            "transform"
                | "translate"
                | "rotate"
                | "writing-mode"
                | "position"
                | "vertical-align"
                | "flex-direction"
        ) || result.insert(d.name, d.value).is_some()
        {
            return None;
        }
    }
    Some(result)
}

pub(super) fn only_child(node: &Handle) -> Option<Handle> {
    let children = node.children.borrow();
    let [child] = children.as_slice() else {
        return None;
    };
    Some(child.clone())
}

pub(super) fn leaf_text(node: &Handle) -> Option<String> {
    let NodeData::Text { contents } = &node.data else {
        return None;
    };
    Some(contents.borrow().to_string())
}

pub(super) fn pixels(value: &str) -> Option<f64> {
    match value.strip_suffix("px")?.parse() {
        Ok(value) => Some(value),
        Err(error) => {
            tracing::debug!(?error, "invalid pixel value");
            None
        }
    }
}
