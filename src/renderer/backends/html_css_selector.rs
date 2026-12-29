use super::html_css::HtmlAttributes;

#[path = "html_css_selector_ancestor.rs"]
mod ancestor;
#[path = "html_css_selector_attribute.rs"]
mod attribute;
#[path = "html_css_selector_compound.rs"]
mod compound;
#[path = "html_css_selector_match.rs"]
mod matching;
#[path = "html_css_selector_nth.rs"]
mod nth;
#[path = "html_css_selector_parse.rs"]
mod parse;

#[cfg(test)]
#[path = "html_css_selector_focus_tests.rs"]
mod focus_tests;

const CLASS_SPECIFICITY: u16 = 10;
const ID_SPECIFICITY: u16 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CssPseudoElement {
    Before,
    After,
}

#[derive(Debug, Clone, Copy, Default)]
pub(super) struct CssInteractionState {
    pub(super) hovered: bool,
    pub(super) focused: bool,
    pub(super) focus_visible: bool,
}

#[derive(Debug, Clone)]
pub(super) struct CssAncestor {
    tag: String,
    attributes: HtmlAttributes,
    sibling_index: usize,
    sibling_type_index: usize,
    sibling_type_count: usize,
    hovered: bool,
    focused: bool,
    focus_visible: bool,
}

#[derive(Debug)]
pub(super) struct CssSelector {
    compounds: Vec<CssCompoundSelector>,
    combinators: Vec<CssCombinator>,
    inherited_from_body: bool,
}

#[derive(Debug)]
struct CssCompoundSelector {
    tag: Option<String>,
    classes: Vec<String>,
    id: Option<String>,
    attributes: Vec<CssAttributeSelector>,
    root: bool,
    hovered: bool,
    focused: bool,
    focus_visible: bool,
    disabled: bool,
    not_disabled: bool,
    checked: bool,
    nth_child: Option<CssNthExpression>,
    first_of_type: bool,
    last_of_type: bool,
    only_of_type: bool,
    first_child: bool,
    last_child: bool,
    only_child: bool,
    pseudo_element: Option<CssPseudoElement>,
}

#[derive(Debug)]
struct CssAttributeSelector {
    name: String,
    matching: CssAttributeMatch,
}

#[derive(Debug)]
enum CssAttributeMatch {
    Exists,
    Equals(String),
    Prefix(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CssNthExpression {
    step: i32,
    offset: i32,
}

#[derive(Debug, Clone, Copy)]
enum CssCombinator {
    Descendant,
    Child,
}

impl CssSelector {
    pub(super) fn parse(raw: &str) -> Option<Self> {
        parse::selector(raw)
    }

    pub(super) fn matches_static_snapshot(&self, tag: &str, attributes: &HtmlAttributes) -> bool {
        self.inherited_from_body
            || (self.pseudo_element().is_none()
                && self.static_snapshot_supported()
                && self.matches(tag, attributes, &[]))
    }

    fn static_snapshot_supported(&self) -> bool {
        self.compounds.len() == 1
            && self.compounds[0].classes.len() <= 1
            && self.compounds[0].attributes.is_empty()
            && self.compounds[0].specificity() > 0
    }

    pub(super) fn specificity(&self) -> u16 {
        self.compounds
            .iter()
            .map(CssCompoundSelector::specificity)
            .sum()
    }

    pub(super) fn static_snapshot_specificity(&self) -> u16 {
        if self.inherited_from_body {
            0
        } else {
            self.specificity()
        }
    }

    pub(super) fn pseudo_element(&self) -> Option<CssPseudoElement> {
        self.compounds
            .last()
            .and_then(|compound| compound.pseudo_element)
    }
}

impl CssCompoundSelector {
    fn specificity(&self) -> u16 {
        let class_specificity = (self.classes.len()
            + self.attributes.len()
            + usize::from(self.root)
            + usize::from(self.hovered)
            + usize::from(self.focused)
            + usize::from(self.focus_visible)
            + usize::from(self.disabled)
            + usize::from(self.not_disabled)
            + usize::from(self.checked)
            + usize::from(self.nth_child.is_some())
            + usize::from(self.first_of_type)
            + usize::from(self.last_of_type)
            + usize::from(self.only_of_type)) as u16
            + (usize::from(self.first_child)
                + usize::from(self.last_child)
                + usize::from(self.only_child)) as u16;
        self.tag.iter().count() as u16
            + class_specificity * CLASS_SPECIFICITY
            + self.pseudo_element.iter().count() as u16
            + self.id.iter().count() as u16 * ID_SPECIFICITY
    }
}

#[cfg(test)]
#[path = "html_css_selector_tests.rs"]
mod tests;
