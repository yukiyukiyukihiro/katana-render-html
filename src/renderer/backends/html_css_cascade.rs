use super::html_css::HtmlAttributes;
use super::html_css_rule::{CssDeclaration, parse_declarations};
use super::html_css_selector::CssAncestor;
use std::str::FromStr;

#[path = "html_css_variables.rs"]
mod variables;

#[cfg(test)]
pub(in crate::renderer::backends) use variables::resolve_css_variables;
pub(in crate::renderer::backends) use variables::{
    resolved_css_values, resolved_css_values_and_variable_overrides,
};

#[derive(Debug, Clone)]
pub(super) struct SelectedDeclaration {
    pub(super) name: String,
    pub(super) value: String,
    pub(super) specificity: u16,
    pub(super) rule_order: usize,
    pub(super) declaration_order: usize,
    pub(super) important: bool,
    pub(super) author_origin: bool,
}

pub(super) fn style_attribute(attributes: &HtmlAttributes) -> &str {
    attributes
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("style"))
        .map_or("", |(_, value)| value.as_str())
}

pub(super) fn select_declaration(
    selected: &mut Vec<SelectedDeclaration>,
    declaration: &CssDeclaration,
    specificity: u16,
    rule_order: usize,
    declaration_order: usize,
    author_origin: bool,
) {
    if declaration.name.eq_ignore_ascii_case("color")
        && !is_valid_color_declaration(&declaration.value)
    {
        return;
    }
    let candidate = SelectedDeclaration {
        name: declaration.name.clone(),
        value: declaration.value.clone(),
        specificity,
        rule_order,
        declaration_order,
        important: declaration.important,
        author_origin,
    };
    replace_selected_declaration(selected, candidate);
}

fn replace_selected_declaration(
    selected: &mut Vec<SelectedDeclaration>,
    candidate: SelectedDeclaration,
) {
    let Some(current) = selected.iter_mut().find(|item| item.name == candidate.name) else {
        selected.push(candidate);
        return;
    };
    if candidate.precedence() >= current.precedence() {
        *current = candidate;
    }
}

pub(in crate::renderer::backends) fn is_css_color(value: &str) -> bool {
    svgtypes::Color::from_str(value.trim()).is_ok()
        || value.trim().eq_ignore_ascii_case("currentcolor")
}

fn is_valid_color_declaration(value: &str) -> bool {
    let value = value.trim();
    is_css_color(value) || css_color_keyword(value) || css_color_function(value)
}

fn css_color_keyword(value: &str) -> bool {
    matches!(
        value.to_ascii_lowercase().as_str(),
        "inherit" | "initial" | "unset" | "revert" | "revert-layer"
    )
}

fn css_color_function(value: &str) -> bool {
    let Some((name, _)) = value.split_once('(') else {
        return false;
    };
    value.ends_with(')')
        && matches!(
            name.to_ascii_lowercase().as_str(),
            "rgb"
                | "rgba"
                | "hsl"
                | "hsla"
                | "hwb"
                | "lab"
                | "lch"
                | "oklab"
                | "oklch"
                | "color"
                | "color-mix"
                | "light-dark"
                | "device-cmyk"
                | "var"
        )
}

impl SelectedDeclaration {
    fn precedence(&self) -> (bool, bool, u16, usize, usize) {
        (
            self.important,
            self.author_origin,
            self.specificity,
            self.rule_order,
            self.declaration_order,
        )
    }
}

fn inherited_custom_declarations(style: &str) -> Vec<CssDeclaration> {
    /* WHY: 通常の祖先styleを全要素・疑似要素で再parseせず、escapeされたcustom名は通常parserで保持する。 */
    if !style.contains("--") && !style.contains('\\') {
        return Vec::new();
    }
    parse_declarations(style)
        .into_iter()
        .filter(|declaration| declaration.name.starts_with("--"))
        .collect()
}

pub(super) fn inherited_custom_properties(ancestors: &[CssAncestor]) -> Vec<SelectedDeclaration> {
    let mut selected = Vec::new();
    for (ancestor_order, ancestor) in ancestors.iter().enumerate() {
        for (declaration_order, declaration) in
            inherited_custom_declarations(style_attribute(ancestor.attributes()))
                .iter()
                .enumerate()
        {
            let inherited = CssDeclaration {
                name: declaration.name.clone(),
                value: declaration.value.clone(),
                important: false,
            };
            select_declaration(
                &mut selected,
                &inherited,
                0,
                ancestor_order,
                declaration_order,
                true,
            );
        }
    }
    selected
}

#[cfg(test)]
#[path = "html_css_cascade_inherited_parse_tests.rs"]
mod inherited_parse_tests;
