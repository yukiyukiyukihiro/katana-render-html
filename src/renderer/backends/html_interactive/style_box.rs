use super::{CssBoxSizing, CssOverflowAxis, CssStyle};

impl CssStyle {
    pub(in super::super) fn explicit_width(&self, available: f32) -> Option<f32> {
        self.width.map(|width| {
            let resolved = self.outer_width(width.resolve(available));
            let resolved = self.max_width.map_or(resolved, |maximum| {
                resolved.min(self.outer_width(maximum.resolve(available)))
            });
            self.minimum_outer_width(available)
                .map_or(resolved, |minimum| resolved.max(minimum))
        })
    }

    pub(in super::super) fn box_width(&self, available: f32) -> f32 {
        let width = self.explicit_width(available).unwrap_or(available);
        let width = self.max_width.map_or(width, |maximum| {
            width.min(self.outer_width(maximum.resolve(available)))
        });
        self.minimum_outer_width(available)
            .map_or(width, |minimum| width.max(minimum))
    }

    pub(in super::super) fn minimum_outer_width(&self, available: f32) -> Option<f32> {
        self.min_width
            .map(|minimum| self.outer_width(minimum.resolve(available)))
    }

    pub(in super::super) fn content_width(&self, outer_width: f32) -> f32 {
        (outer_width - self.horizontal_non_content()).max(0.0)
    }

    pub(in super::super) fn outer_height(&self, css_height: f32) -> f32 {
        match self.box_sizing {
            CssBoxSizing::ContentBox => css_height + self.vertical_non_content(),
            CssBoxSizing::BorderBox => css_height,
        }
    }

    pub(in super::super) fn content_height(&self, outer_height: f32) -> f32 {
        (outer_height - self.vertical_non_content()).max(0.0)
    }

    pub(in super::super) fn children_height(&self) -> Option<f32> {
        self.height.map(|height| match self.box_sizing {
            CssBoxSizing::ContentBox => height,
            CssBoxSizing::BorderBox => self.content_height(height),
        })
    }

    pub(in super::super) fn minimum_outer_height(&self) -> f32 {
        self.outer_height(self.min_height)
    }

    pub(in super::super) fn clips_overflow(&self) -> bool {
        let (x, y) = self.computed_overflow_axes();
        [x, y]
            .into_iter()
            .any(|axis| axis != CssOverflowAxis::Visible)
    }

    pub(in super::super) fn specified_overflow_axes(&self) -> (CssOverflowAxis, CssOverflowAxis) {
        (self.overflow_x, self.overflow_y)
    }

    pub(in super::super) fn computed_overflow_axes(&self) -> (CssOverflowAxis, CssOverflowAxis) {
        fn computed_axis(axis: CssOverflowAxis, other: CssOverflowAxis) -> CssOverflowAxis {
            match (axis, other) {
                (CssOverflowAxis::Visible, other)
                    if !matches!(other, CssOverflowAxis::Visible | CssOverflowAxis::Clip) =>
                {
                    CssOverflowAxis::Auto
                }
                (CssOverflowAxis::Clip, other)
                    if !matches!(other, CssOverflowAxis::Visible | CssOverflowAxis::Clip) =>
                {
                    CssOverflowAxis::Hidden
                }
                _ => axis,
            }
        }

        let (x, y) = self.specified_overflow_axes();
        let computed = (computed_axis(x, y), computed_axis(y, x));
        if self.overflow == super::CssOverflow::Clip
            && computed == (CssOverflowAxis::Visible, CssOverflowAxis::Visible)
        {
            /* WHY: 旧来の内部呼び出しがlegacy fieldだけを直接設定する経路を維持する。 */
            (CssOverflowAxis::Clip, CssOverflowAxis::Clip)
        } else {
            computed
        }
    }

    pub(in super::super) fn assign_outer_width(&mut self, outer_width: f32) {
        self.width = Some(super::CssLength::Px(match self.box_sizing {
            CssBoxSizing::ContentBox => self.content_width(outer_width),
            CssBoxSizing::BorderBox => outer_width,
        }));
        self.min_width = None;
        self.max_width = None;
    }

    pub(in super::super) fn assign_outer_height(&mut self, outer_height: f32) {
        self.height = Some(match self.box_sizing {
            CssBoxSizing::ContentBox => self.content_height(outer_height),
            CssBoxSizing::BorderBox => outer_height,
        });
        self.max_height = None;
    }

    pub(in super::super) fn assign_margin_box_height(&mut self, margin_box_height: f32) {
        let outer_height = (margin_box_height - self.margin_top - self.margin_bottom).max(0.0);
        self.assign_outer_height(outer_height);
    }

    pub(in super::super) fn outer_width(&self, css_width: f32) -> f32 {
        match self.box_sizing {
            CssBoxSizing::ContentBox => css_width + self.horizontal_non_content(),
            CssBoxSizing::BorderBox => css_width,
        }
    }

    pub(in super::super) fn intrinsic_outer_width(&self, content_width: f32) -> f32 {
        content_width + self.horizontal_non_content()
    }

    pub(in super::super) fn intrinsic_outer_height(&self, content_height: f32) -> f32 {
        content_height + self.vertical_non_content()
    }

    pub(in super::super) fn flex_basis_outer_width(&self, css_basis: f32) -> f32 {
        self.outer_width(css_basis)
            .max(self.horizontal_non_content())
    }

    fn horizontal_non_content(&self) -> f32 {
        self.padding_left
            + self.padding_right
            + self.border_left_width()
            + self.border_right_width()
    }

    fn vertical_non_content(&self) -> f32 {
        self.padding_top
            + self.padding_bottom
            + self.border_top_width()
            + self.border_bottom_width()
    }
}

#[cfg(test)]
#[path = "style_box_tests.rs"]
mod tests;

#[path = "style_box_borders.rs"]
mod borders;
