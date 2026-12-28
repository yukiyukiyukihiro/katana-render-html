use super::super::html_browser::{HtmlBrowserError, HtmlBrowserViewport};
use super::layout_scroll_extent::clip_contains_point;
use super::types::{ElementBox, HitTarget, LayoutResult};
use super::{HtmlInteractiveSession, runtime_failure};

#[path = "session_geometry_intersection.rs"]
mod intersection;
#[path = "session_geometry_positioning.rs"]
mod positioning;

use intersection::intersection_metadata;

impl HtmlInteractiveSession {
    pub(super) fn store_layout_geometry(&mut self, layout: LayoutResult) {
        if self.runtime.is_scriptless() {
            self.published_anchors = layout.anchor_positions;
        }
        self.hit_targets = layout.hit_targets;
        self.element_boxes = layout.element_boxes;
        self.scroll_geometry.content_height = layout.content_height;
        self.scroll_geometry.content_width = layout.content_width;
        self.scroll_geometry.viewport_overflow = layout.viewport_overflow;
    }

    pub(super) fn update_scroll(&mut self, render: &LayoutResult) -> bool {
        let previous = (self.scroll_geometry.scroll_x, self.scroll_geometry.scroll_y);
        self.scroll_geometry.scroll_x = self.scroll_geometry.scroll_x.clamp(
            0.0,
            maximum_axis_scroll(render.content_width, self.viewport.logical_width()),
        );
        self.scroll_geometry.scroll_y = self
            .scroll_geometry
            .scroll_y
            .clamp(0.0, max_scroll_for(render, self.viewport));
        previous != (self.scroll_geometry.scroll_x, self.scroll_geometry.scroll_y)
    }

    pub(super) fn sync_intersection_geometry(
        &mut self,
        render: &LayoutResult,
    ) -> Result<bool, HtmlBrowserError> {
        self.sync_intersection_geometry_from_boxes(&render.element_boxes)
    }

    pub(super) fn sync_intersection_geometry_from_current_layout(
        &mut self,
    ) -> Result<bool, HtmlBrowserError> {
        let boxes = self.element_boxes.clone();
        self.sync_intersection_geometry_from_boxes(&boxes)
    }

    fn sync_intersection_geometry_from_boxes(
        &mut self,
        boxes: &[ElementBox],
    ) -> Result<bool, HtmlBrowserError> {
        self.runtime
            .update_layout_metrics_xy_with_intersection_metadata(
                self.viewport.logical_width(),
                self.viewport.logical_height(),
                (self.scroll_geometry.scroll_x, self.scroll_geometry.scroll_y),
                boxes.iter().map(|element| {
                    let (x, y, width, height) = element.transformed_axis_aligned();
                    (
                        (element.node_id, x, y, width, height, 0.0),
                        Some(intersection_metadata(element)),
                    )
                }),
            )
            .map_err(runtime_failure)
    }

    pub(super) fn hit_target_at(&self, x: f32, y: f32) -> Option<&HitTarget> {
        let (x, document_y) = self.document_point(x, y);
        self.hit_targets.iter().rev().find(|target| {
            contains(*target, x, document_y)
                && hit_owner_is_visible(&self.element_boxes, target.node_id, x, document_y)
        })
    }

    pub(super) fn element_at(&self, x: f32, y: f32) -> Option<&ElementBox> {
        let (x, document_y) = self.document_point(x, y);
        self.element_boxes.iter().rev().find(|element| {
            contains(*element, x, document_y)
                && visible_through_overflow_clips(element, x, document_y)
        })
    }

    fn document_point(&self, x: f32, y: f32) -> (f32, f32) {
        let scale = self.viewport.device_scale_factor;
        (
            x / scale + self.scroll_geometry.scroll_x,
            y / scale + self.scroll_geometry.scroll_y,
        )
    }

    pub(super) fn max_scroll(&self) -> f32 {
        maximum_document_scroll(self.scroll_geometry.content_height, self.viewport)
    }

    pub(super) fn max_scroll_x(&self) -> f32 {
        maximum_axis_scroll(
            self.scroll_geometry.content_width,
            self.viewport.logical_width(),
        )
    }
}

pub(super) fn max_scroll_for(render: &LayoutResult, viewport: HtmlBrowserViewport) -> f32 {
    maximum_document_scroll(render.content_height, viewport)
}

fn maximum_document_scroll(content_height: f32, viewport: HtmlBrowserViewport) -> f32 {
    /* WHY: ChromeのscrollHeightは整数CSS pixelへ丸められ、終端もその値を基準にする。 */
    maximum_axis_scroll(content_height, viewport.logical_height())
}

fn maximum_axis_scroll(content_extent: f32, viewport_extent: f32) -> f32 {
    (content_extent.round() - viewport_extent).max(0.0)
}

trait BoxGeometry {
    fn x(&self) -> f32;
    fn y(&self) -> f32;
    fn width(&self) -> f32;
    fn height(&self) -> f32;
}

impl BoxGeometry for HitTarget {
    fn x(&self) -> f32 {
        self.x
    }

    fn y(&self) -> f32 {
        self.y
    }

    fn width(&self) -> f32 {
        self.width
    }

    fn height(&self) -> f32 {
        self.height
    }
}

impl BoxGeometry for ElementBox {
    fn x(&self) -> f32 {
        self.x
    }

    fn y(&self) -> f32 {
        self.y
    }

    fn width(&self) -> f32 {
        self.width
    }

    fn height(&self) -> f32 {
        self.height
    }
}

fn contains(target: &impl BoxGeometry, x: f32, y: f32) -> bool {
    x >= target.x()
        && x <= target.x() + target.width()
        && y >= target.y()
        && y <= target.y() + target.height()
}

fn hit_owner_is_visible(element_boxes: &[ElementBox], node_id: u64, x: f32, y: f32) -> bool {
    element_boxes
        .iter()
        .rev()
        .find(|element| element.node_id == node_id)
        .is_some_and(|element| visible_through_overflow_clips(element, x, y))
}

fn visible_through_overflow_clips(element: &ElementBox, x: f32, y: f32) -> bool {
    element
        .overflow_clips
        .iter()
        .all(|clip| clip_contains_point(clip, x, y))
}

#[cfg(test)]
#[path = "session_geometry_document_scroll_tests.rs"]
mod document_scroll_tests;

#[cfg(test)]
#[path = "session_geometry_overflow_clip_hit_tests.rs"]
mod overflow_clip_hit_tests;
