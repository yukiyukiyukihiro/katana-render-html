use super::HtmlDomBridgeState;
#[cfg(test)]
use super::LayoutMetric;
use super::LayoutMetricWithIntersection;
use std::collections::HashMap;

const TRIGONOMETRIC_ZERO_EPSILON: f32 = 0.000_001;
const FULL_ROTATION_DEGREES: f32 = 360.0;

#[derive(Default)]
pub(super) struct HtmlLayoutMetrics {
    viewport_width: f32,
    viewport_height: f32,
    scroll_x: f32,
    scroll_y: f32,
    boxes: HashMap<u64, HtmlLayoutBox>,
}

impl HtmlLayoutMetrics {
    fn update_viewport_and_scroll(
        &mut self,
        viewport_width: f32,
        viewport_height: f32,
        scroll_offset: (f32, f32),
    ) {
        self.viewport_width = viewport_width;
        self.viewport_height = viewport_height;
        self.scroll_x = scroll_offset.0;
        self.scroll_y = scroll_offset.1;
    }

    fn replace_boxes(&mut self, boxes: impl IntoIterator<Item = LayoutMetricWithIntersection>) {
        let boxes = boxes.into_iter().map(
            |((node_id, x, y, width, height, rotation_degrees), intersection_metadata)| {
                (
                    node_id,
                    HtmlLayoutBox {
                        x,
                        y,
                        width,
                        height,
                        rotation_degrees,
                        intersection_metadata,
                    },
                )
            },
        );
        let (minimum, maximum) = boxes.size_hint();
        if maximum == Some(minimum) && minimum >= self.boxes.len() {
            /* WHY: 同じ規模の画面更新で確保領域を使い回し、要素が減ったときは保持しない。 */
            self.boxes.clear();
            self.boxes.extend(boxes);
        } else {
            self.boxes = boxes.collect();
        }
    }
}

#[derive(Clone)]
struct HtmlLayoutBox {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    rotation_degrees: f32,
    intersection_metadata: Option<String>,
}

impl HtmlDomBridgeState {
    #[cfg(test)]
    pub(crate) fn set_layout_metrics(
        &self,
        viewport_width: f32,
        viewport_height: f32,
        scroll_y: f32,
        boxes: impl IntoIterator<Item = LayoutMetric>,
    ) {
        self.set_layout_metrics_xy(
            viewport_width,
            viewport_height,
            (0.0, scroll_y),
            boxes.into_iter().map(|geometry| (geometry, None)),
        );
    }

    pub(crate) fn set_layout_metrics_xy(
        &self,
        viewport_width: f32,
        viewport_height: f32,
        scroll_offset: (f32, f32),
        boxes: impl IntoIterator<Item = LayoutMetricWithIntersection>,
    ) {
        let mut metrics = self.layout_metrics.borrow_mut();
        metrics.update_viewport_and_scroll(viewport_width, viewport_height, scroll_offset);
        metrics.replace_boxes(boxes);
    }

    pub(super) fn layout_metrics_json(&self) -> String {
        let metrics = self.layout_metrics.borrow();
        format!(
            "{{\"width\":{},\"height\":{},\"scrollX\":{},\"scrollY\":{}}}",
            json_number(metrics.viewport_width),
            json_number(metrics.viewport_height),
            json_number(metrics.scroll_x),
            json_number(metrics.scroll_y),
        )
    }

    pub(super) fn bounding_client_rect_json(&self, node_id: u64) -> String {
        let metrics = self.layout_metrics.borrow();
        let Some(rect) = metrics.boxes.get(&node_id) else {
            return empty_rect_json();
        };
        let rect = rect.clone().rotated_axis_aligned();
        let left = rect.x - metrics.scroll_x;
        let top = rect.y - metrics.scroll_y;
        let right = left + rect.width;
        let bottom = top + rect.height;
        format!(
            "{{\"x\":{},\"y\":{},\"width\":{},\"height\":{},\"top\":{},\"right\":{},\"bottom\":{},\"left\":{}}}",
            json_number(left),
            json_number(top),
            json_number(rect.width),
            json_number(rect.height),
            json_number(top),
            json_number(right),
            json_number(bottom),
            json_number(left),
        )
    }

    pub(super) fn has_layout_box(&self, node_id: u64) -> bool {
        self.layout_metrics.borrow().boxes.contains_key(&node_id)
    }

    pub(super) fn intersection_metadata_json(&self, node_id: u64) -> String {
        self.layout_metrics
            .borrow()
            .boxes
            .get(&node_id)
            .and_then(|layout_box| layout_box.intersection_metadata.clone())
            .unwrap_or_else(|| "null".to_string())
    }
}

impl HtmlLayoutBox {
    fn rotated_axis_aligned(self) -> Self {
        let rotation_degrees = self.rotation_degrees.rem_euclid(FULL_ROTATION_DEGREES);
        if rotation_degrees == 0.0 {
            return self;
        }
        let (mut sin, mut cos) = rotation_degrees.to_radians().sin_cos();
        if sin.abs() < TRIGONOMETRIC_ZERO_EPSILON {
            sin = 0.0;
        }
        if cos.abs() < TRIGONOMETRIC_ZERO_EPSILON {
            cos = 0.0;
        }
        let width = self.width * cos.abs() + self.height * sin.abs();
        let height = self.width * sin.abs() + self.height * cos.abs();
        Self {
            x: self.x + (self.width - width) / 2.0,
            y: self.y + (self.height - height) / 2.0,
            width,
            height,
            rotation_degrees: self.rotation_degrees,
            intersection_metadata: self.intersection_metadata,
        }
    }
}

fn empty_rect_json() -> String {
    "{\"x\":0,\"y\":0,\"width\":0,\"height\":0,\"top\":0,\"right\":0,\"bottom\":0,\"left\":0}"
        .to_string()
}

fn json_number(value: f32) -> String {
    if value.is_finite() {
        value.to_string()
    } else {
        "0".to_string()
    }
}

#[cfg(test)]
#[path = "dom_state_geometry_tests.rs"]
mod tests;
