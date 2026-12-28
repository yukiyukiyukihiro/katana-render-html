pub use super::scroll_metrics::{HtmlBrowserOverflowPolicy, HtmlBrowserScrollMetrics};
use super::{HtmlBrowserError, HtmlBrowserOrigin, HtmlBrowserViewport};
use serde::{Deserialize, Serialize};

const RGBA8_BYTES_PER_PIXEL: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HtmlBrowserPixelFormat {
    Rgba8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HtmlBrowserFrame {
    pub generation: u64,
    pub origin: HtmlBrowserOrigin,
    pub viewport: HtmlBrowserViewport,
    #[serde(default)]
    pub scroll_y: f32,
    #[serde(default)]
    pub content_height: f32,
    pub pixel_format: HtmlBrowserPixelFormat,
    pub pixels: Vec<u8>,
}

impl HtmlBrowserFrame {
    pub fn new(
        generation: u64,
        origin: HtmlBrowserOrigin,
        viewport: HtmlBrowserViewport,
        pixel_format: HtmlBrowserPixelFormat,
        pixels: Vec<u8>,
    ) -> Result<Self, HtmlBrowserError> {
        viewport.validate()?;
        let expected_bytes = (viewport.width as usize)
            .checked_mul(viewport.height as usize)
            .and_then(|pixels| pixels.checked_mul(RGBA8_BYTES_PER_PIXEL))
            .ok_or(HtmlBrowserError::FrameDimensionsOverflow)?;
        if pixels.len() != expected_bytes {
            return Err(HtmlBrowserError::InvalidFrameBufferSize {
                actual_bytes: pixels.len(),
                expected_bytes,
            });
        }
        Ok(Self {
            generation,
            origin,
            viewport,
            scroll_y: 0.0,
            content_height: 0.0,
            pixel_format,
            pixels,
        })
    }

    pub(crate) fn with_layout_metrics(mut self, scroll_y: f32, content_height: f32) -> Self {
        self.scroll_y = scroll_y;
        self.content_height = content_height;
        self
    }
}

#[cfg(test)]
#[path = "frame_tests.rs"]
mod tests;
