use super::super::super::super::super::html_document::HtmlDocumentNode;
use super::super::super::super::style::{CssStyle, CssWhiteSpace};

#[path = "layout_table_inline_metrics.rs"]
mod inline_metrics;
#[path = "layout_table_nowrap_intrinsic.rs"]
mod nowrap_intrinsic;
#[cfg(test)]
use inline_metrics::child_style;
use inline_metrics::{
    normal_children_min_content_width, table_min_content_text_width, table_no_wrap_text_width,
};

#[cfg(test)]
#[path = "layout_table_intrinsic_coverage_gap_tests.rs"]
mod coverage_gaps;

pub(super) struct TableIntrinsic;

impl TableIntrinsic {
    pub(super) fn min_content_width(node: &HtmlDocumentNode, style: &CssStyle) -> f32 {
        if style.white_space == CssWhiteSpace::NoWrap {
            return match node {
                HtmlDocumentNode::Text(text) => table_no_wrap_text_width(text, style),
                HtmlDocumentNode::Element { children, .. } => {
                    let width = nowrap_intrinsic::min_content_width(children, style);
                    style.intrinsic_outer_width(width)
                }
            };
        }
        match node {
            HtmlDocumentNode::Text(text) => table_min_content_text_width(text, style),
            HtmlDocumentNode::Element { children, .. } => {
                let width = normal_children_min_content_width(children, style);
                style.intrinsic_outer_width(width)
            }
        }
    }
}

#[cfg(test)]
#[path = "layout_table_intrinsic_tests.rs"]
mod tests;
