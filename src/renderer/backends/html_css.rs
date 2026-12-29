use super::html_css_rule::{CssRule, parse_rules};
use super::html_css_selector::{CssAncestor, CssPseudoElement};
use super::html_css_sources::{INTERACTIVE_USER_AGENT_STYLES, inline_styles, interactive_styles};
use markup5ever_rcdom::Handle;
use std::{cell::RefCell, collections::HashMap};

#[path = "html_css_apply.rs"]
mod apply;
#[path = "html_css_generated_content.rs"]
mod generated_content;
#[path = "html_css_pseudo.rs"]
mod pseudo;
#[path = "html_css_resolution.rs"]
mod resolution;

pub(super) use generated_content::{CssGeneratedContent, CssPseudoStyle};

pub(super) type HtmlAttributes = Vec<(String, String)>;

pub(super) struct CssPseudoRequest<'a> {
    pub(super) tag: &'a str,
    pub(super) attributes: &'a HtmlAttributes,
    pub(super) ancestors: &'a [CssAncestor],
    pub(super) inheritance_ancestors: &'a [CssAncestor],
    pub(super) sibling_index: usize,
    pub(super) sibling_type_index: usize,
    pub(super) sibling_type_count: usize,
    pub(super) hovered: bool,
    pub(super) focused: bool,
    pub(super) focus_visible: bool,
    pub(super) pseudo_element: CssPseudoElement,
}

const DEFAULT_CSS_VIEWPORT_WIDTH: f32 = 1024.0;

#[derive(Debug)]
pub(super) struct StaticCss {
    rules: std::rc::Rc<[CssRule]>,
    has_variable_declarations: bool,
    mode: CssResolutionMode,
    viewport_width: f32,
    input_author_frame_sources: RefCell<HashMap<u64, String>>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum CssResolutionMode {
    #[default]
    StaticSnapshot,
    InteractiveRuntime,
}

impl StaticCss {
    pub(super) fn from_document(document: &Handle) -> Self {
        Self::with_mode(document, CssResolutionMode::StaticSnapshot)
    }

    #[cfg(test)]
    pub(super) fn for_interactive_document_with_styles_at_width(
        document: &Handle,
        external_stylesheets: &HashMap<String, String>,
        viewport_width: f32,
    ) -> Self {
        Self::with_interactive_rules(
            &InteractiveRulesCache::default(),
            document,
            external_stylesheets,
            viewport_width,
        )
    }

    pub(super) fn with_interactive_rules(
        cache: &InteractiveRulesCache,
        document: &Handle,
        external_stylesheets: &HashMap<String, String>,
        viewport_width: f32,
    ) -> Self {
        let (rules, has_variable_declarations) =
            cache.rules(interactive_styles(document, external_stylesheets));
        Self {
            rules,
            has_variable_declarations,
            mode: CssResolutionMode::InteractiveRuntime,
            viewport_width,
            input_author_frame_sources: RefCell::default(),
        }
    }

    fn with_mode(document: &Handle, mode: CssResolutionMode) -> Self {
        let source = inline_styles(document);
        let rules = parse_rules(&source);
        Self {
            has_variable_declarations: rules_have_variables(&rules),
            rules: rules.into(),
            mode,
            viewport_width: DEFAULT_CSS_VIEWPORT_WIDTH,
            input_author_frame_sources: RefCell::default(),
        }
    }

    pub(super) fn has_variable_declarations(&self) -> bool {
        self.has_variable_declarations
    }

    pub(in crate::renderer::backends) fn record_input_author_frame_source(
        &self,
        node_id: u64,
        source: Option<String>,
    ) {
        if let Some(source) = source {
            self.input_author_frame_sources
                .borrow_mut()
                .insert(node_id, source);
        }
    }

    pub(in crate::renderer::backends) fn take_input_author_frame_sources(
        &self,
    ) -> HashMap<u64, String> {
        std::mem::take(&mut *self.input_author_frame_sources.borrow_mut())
    }
}

#[derive(Default)]
pub(super) struct InteractiveRulesCache(RefCell<Option<InteractiveRules>>);

struct InteractiveRules {
    source: String,
    rules: std::rc::Rc<[CssRule]>,
    has_variables: bool,
}

impl InteractiveRulesCache {
    fn rules(&self, source: String) -> (std::rc::Rc<[CssRule]>, bool) {
        let mut cache = self.0.borrow_mut();
        if let Some(previous) = cache.as_ref().filter(|entry| entry.source == source) {
            return (previous.rules.clone(), previous.has_variables);
        }
        static USER_AGENT_RULE_COUNT: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        let mut parsed = parse_rules(&source);
        let user_agent_count =
            *USER_AGENT_RULE_COUNT.get_or_init(|| parse_rules(INTERACTIVE_USER_AGENT_STYLES).len());
        for rule in parsed.iter_mut().take(user_agent_count) {
            rule.user_agent = true;
        }
        let has_variables = rules_have_variables(&parsed);
        let rules: std::rc::Rc<[CssRule]> = parsed.into();
        *cache = (source.len() <= 16 * 1024 && rules.len() <= 128).then(|| InteractiveRules {
            source,
            rules: rules.clone(),
            has_variables,
        });
        (rules, has_variables)
    }
}

fn rules_have_variables(rules: &[CssRule]) -> bool {
    rules.iter().any(|rule| {
        rule.declarations
            .iter()
            .any(|declaration| declaration.value.contains("var("))
    })
}

#[cfg(test)]
#[path = "html_css_tests.rs"]
mod tests;
