use super::style_box_declaration_overflow::parse_overflow_declaration;
use crate::renderer::backends::html_interactive::document::css_px;
use crate::renderer::backends::html_interactive::style::value::box_sides;
use crate::renderer::backends::html_interactive::style::{
    CssBoxSizing, CssLength, CssOverflow, CssOverflowAxis, CssStyle, normalized_property_name,
};

impl CssStyle {
    pub(crate) fn apply_box_property(&mut self, name: &str, value: &str) -> bool {
        let name = normalized_property_name(name);
        self.apply_box_property_with_name(name.as_ref(), value)
    }

    fn apply_box_property_with_name(&mut self, name: &str, value: &str) -> bool {
        match name {
            "box-sizing" => return self.apply_simple_box_property("box-sizing", value),
            "overflow" | "overflow-x" | "overflow-y" => {
                return self.apply_overflow_property(name, value);
            }
            _ => {}
        }
        if self.apply_border_box_property(name, value) {
            return true;
        }
        if self.apply_spacing_box_property(name, value) {
            return true;
        }
        if self.apply_dimension_box_property(name, value) {
            return true;
        }
        self.apply_position_box_property(name, value)
    }

    fn apply_simple_box_property(&mut self, name: &str, value: &str) -> bool {
        match name {
            "box-sizing" => {
                self.apply_box_sizing(value);
                true
            }
            "overflow" => {
                self.apply_overflow(value);
                true
            }
            _ => false,
        }
    }

    fn apply_overflow_property(&mut self, name: &str, value: &str) -> bool {
        if !matches!(name, "overflow" | "overflow-x" | "overflow-y") {
            return false;
        }
        let Some(assignment) = parse_overflow_declaration(name, value) else {
            return true;
        };
        if let Some(axis) = assignment.x {
            self.overflow_x = axis;
        }
        if let Some(axis) = assignment.y {
            self.overflow_y = axis;
        }
        self.sync_legacy_overflow();
        true
    }

    fn apply_border_box_property(&mut self, name: &str, value: &str) -> bool {
        match name {
            "border-width" => {
                self.apply_border_widths(value);
                true
            }
            "border-top-width"
            | "border-right-width"
            | "border-bottom-width"
            | "border-left-width" => {
                self.apply_border_side_width(name, value);
                true
            }
            "border-radius" => {
                self.apply_border_radius(value);
                true
            }
            _ => false,
        }
    }

    fn apply_spacing_box_property(&mut self, name: &str, value: &str) -> bool {
        match name {
            "padding" | "padding-top" | "padding-right" | "padding-bottom" | "padding-left" => {
                self.apply_padding_property(name, value);
                true
            }
            "margin" | "margin-top" | "margin-right" | "margin-bottom" | "margin-left" => {
                self.apply_margin_property(name, value);
                true
            }
            _ => false,
        }
    }

    fn apply_dimension_box_property(&mut self, name: &str, value: &str) -> bool {
        match name {
            "width" | "min-width" | "max-width" | "height" | "min-height" | "max-height" => {
                self.apply_dimensions(name, value);
                true
            }
            _ => false,
        }
    }

    fn apply_position_box_property(&mut self, name: &str, value: &str) -> bool {
        if matches!(name, "inset" | "top" | "right" | "bottom" | "left") {
            self.apply_inset(name, value);
            return true;
        }
        false
    }

    fn apply_border_radius(&mut self, value: &str) {
        let Some(radius) = CssLength::parse(
            value,
            self.font_size,
            self.viewport_width,
            self.viewport_height,
        ) else {
            return;
        };
        self.border_radius = radius;
        self.explicit_border_radius = true;
    }

    fn apply_border_widths(&mut self, value: &str) {
        let Some([top, right, bottom, left]) = box_sides(
            value,
            self.font_size,
            self.viewport_width,
            self.viewport_height,
            false,
        ) else {
            return;
        };
        self.border_width_explicit = true;
        self.border_width = top;
        self.border_top_width = None;
        self.border_right_width = (right != top).then_some(right);
        self.border_bottom_width = (bottom != top).then_some(bottom);
        self.border_left_width = (left != top).then_some(left);
    }

    fn apply_border_side_width(&mut self, name: &str, value: &str) {
        let Some(width) = css_px(value) else {
            return;
        };
        let side = name
            .strip_prefix("border-")
            .and_then(|value| value.strip_suffix("-width"));
        if let Some(side) = side {
            self.set_border_side_width(side, width);
        }
    }

    fn apply_box_sizing(&mut self, value: &str) {
        self.box_sizing = match value.trim().to_ascii_lowercase().as_str() {
            "border-box" => CssBoxSizing::BorderBox,
            "content-box" => CssBoxSizing::ContentBox,
            _ => self.box_sizing,
        };
    }

    fn apply_overflow(&mut self, value: &str) {
        let _ = self.apply_overflow_property("overflow", value);
    }

    fn sync_legacy_overflow(&mut self) {
        self.overflow = CssOverflow::Visible;
        let (x, y) = self.computed_overflow_axes();
        self.overflow = if [x, y]
            .into_iter()
            .any(|axis| axis != CssOverflowAxis::Visible)
        {
            CssOverflow::Clip
        } else {
            CssOverflow::Visible
        };
    }
}

#[cfg(test)]
#[path = "style_box_declaration_apply_tests.rs"]
mod tests;
