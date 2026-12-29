use super::{CssStyle, normalized_property_name};

#[cfg(test)]
#[path = "style_writing_mode_tests.rs"]
mod tests;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::renderer::backends::html_interactive) enum CssWritingMode {
    #[default]
    HorizontalTb,
    VerticalRl,
    VerticalLr,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::renderer::backends::html_interactive) enum CssTextOrientation {
    #[default]
    Mixed,
    Upright,
    Sideways,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::renderer::backends::html_interactive) struct CssTextFlow {
    pub(in crate::renderer::backends::html_interactive) writing_mode: CssWritingMode,
    pub(in crate::renderer::backends::html_interactive) orientation: CssTextOrientation,
}

impl CssStyle {
    pub(super) fn apply_text_flow_declaration(&mut self, name: &str, value: &str) -> bool {
        /* WHY: 全宣言がこの経路を通るため、対象のプロパティだけ値を比較する。 */
        match normalized_property_name(name).as_ref() {
            "text-overflow" => self.apply_text_overflow(value.trim()),
            "writing-mode" => self.text_flow.apply_writing_mode(value.trim()),
            "text-orientation" => self.text_flow.apply_orientation(value.trim()),
            _ => return false,
        }
        true
    }

    fn apply_text_overflow(&mut self, value: &str) {
        if value.eq_ignore_ascii_case("ellipsis") {
            self.text_overflow_ellipsis = true;
        } else if ["clip", "initial", "unset"]
            .iter()
            .any(|s| value.eq_ignore_ascii_case(s))
        {
            self.text_overflow_ellipsis = false;
        }
    }

    pub(super) fn apply_inherited_text_flow(
        &mut self,
        name: &str,
        value: &str,
        inherited: CssTextFlow,
    ) -> bool {
        let value = value.trim();
        if !value.eq_ignore_ascii_case("inherit") && !value.eq_ignore_ascii_case("unset") {
            return false;
        }
        if name.eq_ignore_ascii_case("writing-mode") {
            self.text_flow.writing_mode = inherited.writing_mode;
        } else if name.eq_ignore_ascii_case("text-orientation") {
            self.text_flow.orientation = inherited.orientation;
        } else {
            return false;
        }
        true
    }
}

impl CssTextFlow {
    fn apply_writing_mode(&mut self, value: &str) {
        if value.eq_ignore_ascii_case("horizontal-tb") || value.eq_ignore_ascii_case("initial") {
            self.writing_mode = CssWritingMode::HorizontalTb;
        } else if value.eq_ignore_ascii_case("vertical-rl") {
            self.writing_mode = CssWritingMode::VerticalRl;
        } else if value.eq_ignore_ascii_case("vertical-lr") {
            self.writing_mode = CssWritingMode::VerticalLr;
        }
    }

    fn apply_orientation(&mut self, value: &str) {
        if value.eq_ignore_ascii_case("mixed") || value.eq_ignore_ascii_case("initial") {
            self.orientation = CssTextOrientation::Mixed;
        } else if value.eq_ignore_ascii_case("upright") {
            self.orientation = CssTextOrientation::Upright;
        } else if value.eq_ignore_ascii_case("sideways") {
            self.orientation = CssTextOrientation::Sideways;
        }
    }
}
