use super::*;

impl CssStyle {
    pub(in super::super::super) fn border_top_width(&self) -> f32 {
        self.used_border_width(self.border_top_style, self.border_top_width)
    }

    pub(in super::super::super) fn border_right_width(&self) -> f32 {
        self.used_border_width(self.border_right_style, self.border_right_width)
    }

    pub(in super::super::super) fn border_bottom_width(&self) -> f32 {
        self.used_border_width(self.border_bottom_style, self.border_bottom_width)
    }

    pub(in super::super::super) fn border_left_width(&self) -> f32 {
        self.used_border_width(self.border_left_style, self.border_left_width)
    }

    pub(in super::super::super) fn border_top_color(&self) -> Option<&str> {
        self.border_top_color.as_deref().or(self.border.as_deref())
    }

    pub(in super::super::super) fn border_right_color(&self) -> Option<&str> {
        self.border_right_color
            .as_deref()
            .or(self.border.as_deref())
    }

    pub(in super::super::super) fn border_bottom_color(&self) -> Option<&str> {
        self.border_bottom_color
            .as_deref()
            .or(self.border.as_deref())
    }

    pub(in super::super::super) fn border_left_color(&self) -> Option<&str> {
        self.border_left_color.as_deref().or(self.border.as_deref())
    }

    pub(in super::super::super) fn has_border_edge_overrides(&self) -> bool {
        self.border.is_some()
            || self.border_top_width.is_some()
            || self.border_right_width.is_some()
            || self.border_bottom_width.is_some()
            || self.border_left_width.is_some()
            || self.border_top_color.is_some()
            || self.border_right_color.is_some()
            || self.border_bottom_color.is_some()
            || self.border_left_color.is_some()
    }
}
