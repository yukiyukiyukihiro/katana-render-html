use crate::renderer::backends::html_interactive::parse_layout_value;
#[path = "style_declaration_border.rs"]
mod declaration_border;

use super::super::rotation::{css_identity_transform, css_rotation_degrees};
use crate::renderer::backends::html_interactive::style::value::{css_line_height, css_number};
use crate::renderer::backends::html_interactive::style::{
    CssClear, CssFloat, CssPosition, CssStyle, CssVerticalAlign, normalized_property_name,
};

impl CssStyle {
    pub(crate) fn apply_vertical_align(&mut self, value: &str, inherited: CssVerticalAlign) {
        self.vertical_align = match value.trim().to_ascii_lowercase().as_str() {
            "baseline" => CssVerticalAlign::Baseline,
            "top" => CssVerticalAlign::Top,
            "middle" => CssVerticalAlign::Middle,
            "bottom" => CssVerticalAlign::Bottom,
            "inherit" => inherited,
            "initial" | "unset" => CssVerticalAlign::Baseline,
            _ => self.vertical_align,
        };
    }

    pub(crate) fn apply(&mut self, name: &str, value: &str) {
        if self.apply_text_flow_declaration(name, value) {
            return;
        }
        if self.apply_outline_declaration(name, value) {
            return;
        }
        if self.apply_border_declaration(name, value) {
            return;
        }
        match normalized_property_name(name).as_ref() {
            "display" => self.apply_display(value),
            "color" => self.apply_color(value),
            "background" | "background-color" => self.apply_background(value),
            "box-shadow" => self.apply_box_shadow(value),
            "opacity" => self.apply_opacity(value),
            "border-collapse" => {
                self.border_collapse = value.trim().eq_ignore_ascii_case("collapse");
            }
            "position" => self.apply_position(value),
            "float" => self.apply_float(value),
            "clear" => self.apply_clear(value, CssClear::None),
            "appearance" | "-webkit-appearance" => self.apply_appearance(value),
            "transform" | "-webkit-transform" => self.apply_transform(value),
            "z-index" => self.apply_z_index(value),
            "list-style" | "list-style-type" => self.apply_list_style(value),
            _ => self.apply_layout_or_font(name, value),
        }
    }

    fn apply_list_style(&mut self, value: &str) {
        let mut recognized = false;
        for token in value.split_whitespace() {
            match token.to_ascii_lowercase().as_str() {
                "none" => {
                    self.list_style_none = true;
                    recognized = true;
                }
                "disc" | "circle" | "square" | "decimal" => {
                    self.list_style_none = false;
                    recognized = true;
                }
                _ => {}
            }
        }
        if !recognized && value.trim().eq_ignore_ascii_case("initial") {
            self.list_style_none = false;
        }
    }

    fn apply_opacity(&mut self, value: &str) {
        if let Ok(opacity) = value.trim().parse::<f32>()
            && opacity.is_finite()
        {
            self.opacity = opacity.clamp(0.0, 1.0);
            self.explicit_opacity = true;
        }
    }

    fn apply_z_index(&mut self, value: &str) {
        if value.trim().eq_ignore_ascii_case("auto") {
            self.z_index = None;
            return;
        }
        let Some(z_index) = parse_layout_value::<i32>(value.trim()) else {
            return;
        };
        self.z_index = Some(z_index);
    }

    fn apply_position(&mut self, value: &str) {
        self.position = match value.trim().to_ascii_lowercase().as_str() {
            "static" => CssPosition::Static,
            "relative" => CssPosition::Relative,
            "absolute" => CssPosition::Absolute,
            "fixed" => CssPosition::Fixed,
            "sticky" => CssPosition::Sticky,
            _ => self.position,
        };
    }

    fn apply_float(&mut self, value: &str) {
        self.float = match value.trim().to_ascii_lowercase().as_str() {
            "none" => CssFloat::None,
            "left" => CssFloat::Left,
            "right" => CssFloat::Right,
            _ => self.float,
        };
    }

    pub(in crate::renderer::backends::html_interactive) fn apply_clear(
        &mut self,
        value: &str,
        inherited: CssClear,
    ) {
        self.clear = match value.trim().to_ascii_lowercase().as_str() {
            "none" => CssClear::None,
            "left" => CssClear::Left,
            "right" => CssClear::Right,
            "both" => CssClear::Both,
            "inherit" => inherited,
            "initial" | "unset" | "revert" | "revert-layer" => CssClear::None,
            _ => self.clear,
        };
    }

    fn apply_appearance(&mut self, value: &str) {
        self.appearance_none = match value.trim().to_ascii_lowercase().as_str() {
            "none" => true,
            "auto" | "initial" | "revert" => false,
            _ => self.appearance_none,
        };
    }

    fn apply_transform(&mut self, value: &str) {
        let value = value.trim();
        if value.eq_ignore_ascii_case("none") {
            self.rotation_degrees = 0.0;
            self.has_transform = false;
        } else if let Some(rotation) = css_rotation_degrees(value) {
            self.rotation_degrees = rotation;
            self.has_transform = true;
        } else if css_identity_transform(value) {
            self.rotation_degrees = 0.0;
            self.has_transform = true;
        }
    }

    fn apply_layout_or_font(&mut self, name: &str, value: &str) {
        if self.apply_box_property(name, value) || self.apply_typography_property(name, value) {
            return;
        }
        if self.apply_multicolumn_property(name, value) {
            return;
        }
        match name.to_ascii_lowercase().as_str() {
            "line-height" => self.apply_line_height(value),
            "gap" => self.apply_gap(value),
            "row-gap" => self.apply_row_gap(value),
            "flex-direction" => {
                self.flex_direction = value.parse().unwrap_or(self.flex_direction);
            }
            "flex-wrap" => self.flex_wrap = value.parse().unwrap_or(self.flex_wrap),
            "flex-grow" => self.flex_grow = css_number(value).unwrap_or(self.flex_grow),
            "flex-shrink" => self.flex_shrink = css_number(value).unwrap_or(self.flex_shrink),
            "flex-basis" => self.apply_flex_basis(value),
            "flex" => self.apply_flex(value),
            "align-items" => self.align_items = parse_layout_value(value).or(self.align_items),
            "justify-content" => {
                self.justify_content = parse_layout_value(value).or(self.justify_content);
            }
            _ => {}
        }
    }

    pub(crate) fn apply_line_height(&mut self, value: &str) {
        let Some((resolved, inherited_factor)) = css_line_height(
            value,
            self.font_size,
            self.viewport_width,
            self.viewport_height,
        ) else {
            return;
        };
        self.line_height = resolved;
        self.line_height_factor = inherited_factor;
        self.normal_line_height = value.trim().eq_ignore_ascii_case("normal");
    }
}

#[cfg(test)]
#[path = "style_declaration_layout_tests.rs"]
mod tests;
