use super::value::{expand_box_values, split_top_level_whitespace};
use super::{
    BLOCK_SIZE_PROPERTY_COUNT, BOX_EDGE_COUNT, BoxSide, CssLength, CssStyle, CssTaffyLengthAuto,
};
use crate::renderer::backends::html_interactive::parse_layout_value;

impl CssStyle {
    pub(super) fn apply_dimensions(&mut self, name: &str, value: &str) {
        match name {
            "width" | "min-width" | "max-width" => self.apply_width_dimension(name, value),
            _ => self.apply_block_dimension(name, value),
        }
    }

    fn apply_block_dimension(&mut self, name: &str, value: &str) {
        let is_auto = value.trim().eq_ignore_ascii_case("auto");
        let percentage = self.block_percentage(value);
        let is_length = percentage.is_some() || self.box_length(value, false).is_some();
        let resolved = is_length.then(|| self.block_length(value)).flatten();
        match name {
            "height" => {
                let is_valid = is_auto || is_length;
                self.update_block_percentage_override(0, percentage, is_valid);
                if is_valid {
                    self.explicit_height_auto = is_auto;
                    self.height = resolved;
                }
            }
            "min-height" => {
                self.update_block_percentage_override(1, percentage, is_auto || is_length);
                self.apply_minimum_height(value);
            }
            "max-height" => {
                let clears_maximum = value.trim().eq_ignore_ascii_case("none");
                let is_valid = is_length || clears_maximum;
                self.update_block_percentage_override(2, percentage, is_valid);
                if is_valid {
                    self.max_height = resolved;
                }
            }
            _ => {}
        }
    }

    fn apply_width_dimension(&mut self, name: &str, value: &str) {
        let resolved = CssLength::parse(
            value,
            self.font_size,
            self.viewport_width,
            self.viewport_height,
        );
        match name {
            "width" => {
                let keyword = value.trim();
                let min_content = keyword.eq_ignore_ascii_case("min-content");
                if resolved.is_some() || min_content || keyword.eq_ignore_ascii_case("auto") {
                    self.explicit_width = resolved.is_some() || min_content;
                    self.width_min_content = min_content;
                    self.width = resolved;
                }
            }
            "min-width" => self.min_width = resolved,
            "max-width" => self.max_width = resolved,
            _ => {}
        }
    }

    fn apply_minimum_height(&mut self, value: &str) {
        if value.trim().eq_ignore_ascii_case("auto") {
            self.min_height = 0.0;
            self.automatic_min_height = true;
        } else if let Some(minimum) = self.block_length(value) {
            self.min_height = minimum;
            self.automatic_min_height = false;
        }
    }

    pub(super) fn apply_inset(&mut self, name: &str, value: &str) {
        if name == "inset" {
            if let Some([top, right, bottom, left]) = self.inset_sides(value) {
                self.inset_top = top;
                self.inset_right = right;
                self.inset_bottom = bottom;
                self.inset_left = left;
                self.taffy_box_overrides.inset = [None; BOX_EDGE_COUNT];
                return;
            }
            let Some(values) = self.inset_override_sides(value) else {
                return;
            };
            /* WHY: 通常解析が失敗しoverride解析が成功する場合は百分率を含む。 */
            self.taffy_box_overrides.inset = values.map(Some);
            return;
        }
        match name {
            "top" => self.apply_inset_side(BoxSide::Top, value),
            "right" => self.apply_inset_side(BoxSide::Right, value),
            "bottom" => self.apply_inset_side(BoxSide::Bottom, value),
            "left" => self.apply_inset_side(BoxSide::Left, value),
            _ => {}
        }
    }

    fn inset_sides(&self, value: &str) -> Option<[Option<f32>; BOX_EDGE_COUNT]> {
        let values = split_top_level_whitespace(value)
            .into_iter()
            .map(|value| self.inset_value(value))
            .collect::<Option<Vec<_>>>()?;
        expand_box_values(&values)
    }

    fn inset_value(&self, value: &str) -> Option<Option<f32>> {
        if value.trim().eq_ignore_ascii_case("auto") {
            Some(None)
        } else {
            self.box_length(value, true).map(Some)
        }
    }

    fn apply_inset_side(&mut self, side: BoxSide, value: &str) {
        if let Some(value) = self.inset_value(value) {
            match side {
                BoxSide::Top => self.inset_top = value,
                BoxSide::Right => self.inset_right = value,
                BoxSide::Bottom => self.inset_bottom = value,
                BoxSide::Left => self.inset_left = value,
            }
            self.taffy_box_overrides.inset[side as usize] = None;
        } else if let Some(value) = self.inset_override_value(value)
            && matches!(value, CssTaffyLengthAuto::Length(CssLength::Percent(_)))
        {
            self.taffy_box_overrides.inset[side as usize] = Some(value);
        }
    }

    fn inset_override_sides(&self, value: &str) -> Option<[CssTaffyLengthAuto; BOX_EDGE_COUNT]> {
        let values = split_top_level_whitespace(value)
            .into_iter()
            .map(|value| self.inset_override_value(value))
            .collect::<Option<Vec<_>>>()?;
        expand_box_values(&values)
    }

    fn inset_override_value(&self, value: &str) -> Option<CssTaffyLengthAuto> {
        if value.trim().eq_ignore_ascii_case("auto") {
            return Some(CssTaffyLengthAuto::Auto);
        }
        if let Some(percent) = value.trim().strip_suffix('%') {
            let percent = parse_layout_value::<f32>(percent.trim())? / 100.0;
            return (percent.is_finite())
                .then_some(CssTaffyLengthAuto::Length(CssLength::Percent(percent)));
        }
        self.box_length(value, true)
            .map(CssLength::Px)
            .map(CssTaffyLengthAuto::Length)
    }

    fn block_length(&self, value: &str) -> Option<f32> {
        if let Some(CssLength::Percent(percent)) = self.block_percentage(value) {
            return self.percentage_height_basis.map(|basis| basis * percent);
        }
        self.box_length(value, false)
    }

    fn block_percentage(&self, value: &str) -> Option<CssLength> {
        match CssLength::parse(
            value,
            self.font_size,
            self.viewport_width,
            self.viewport_height,
        ) {
            Some(CssLength::Percent(percent)) if percent.is_finite() && percent >= 0.0 => {
                Some(CssLength::Percent(percent))
            }
            _ => None,
        }
    }

    fn update_block_percentage_override(
        &mut self,
        property: usize,
        percentage: Option<CssLength>,
        valid: bool,
    ) {
        if valid && property < BLOCK_SIZE_PROPERTY_COUNT {
            self.taffy_box_overrides.block_size[property] = percentage;
        }
    }
}

#[cfg(test)]
#[path = "style_dimension_declaration_tests.rs"]
mod tests;
