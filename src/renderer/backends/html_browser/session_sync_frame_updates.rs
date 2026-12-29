use super::*;

impl HtmlBrowserSession {
    #[cfg(test)]
    pub(super) fn sync_interactive_frame_with_metrics(
        &mut self,
        frame: Option<HtmlBrowserFrame>,
        metrics: Option<HtmlBrowserScrollMetrics>,
    ) -> Result<(), HtmlBrowserError> {
        if let Some(frame) = frame
            && self
                .latest_frame
                .as_ref()
                .is_none_or(|latest| latest.generation != frame.generation)
        {
            self.accept_interactive_frame_with_metrics(
                frame,
                metrics.ok_or_else(|| HtmlBrowserError::RuntimeFailure {
                    error: "interactive frame is missing scroll metrics".to_owned(),
                })?,
            )?;
        } else if let Some(metrics) = metrics {
            let frame =
                self.latest_frame
                    .as_ref()
                    .ok_or_else(|| HtmlBrowserError::RuntimeFailure {
                        error: "interactive scroll metrics are missing their frame".to_owned(),
                    })?;
            Self::validate_interactive_pair(frame, &metrics)?;
            self.latest_scroll_metrics = Some(metrics);
        }
        Ok(())
    }

    pub(super) fn validate_interactive_pair(
        frame: &HtmlBrowserFrame,
        metrics: &HtmlBrowserScrollMetrics,
    ) -> Result<(), HtmlBrowserError> {
        if frame.generation != metrics.generation
            || frame.viewport.logical_width() != metrics.viewport_width
            || frame.viewport.logical_height() != metrics.viewport_height
            || frame.scroll_y != metrics.scroll_y
            || frame.content_height != metrics.content_height
        {
            return Err(HtmlBrowserError::RuntimeFailure {
                error: "interactive frame and scroll metrics generation/viewport mismatch"
                    .to_owned(),
            });
        }
        Ok(())
    }

    #[cfg(test)]
    pub(super) fn accept_interactive_frame_with_metrics(
        &mut self,
        frame: HtmlBrowserFrame,
        metrics: HtmlBrowserScrollMetrics,
    ) -> Result<(), HtmlBrowserError> {
        Self::validate_interactive_pair(&frame, &metrics)?;
        let previous_origin = self.source.origin.clone();
        if previous_origin.is_same_document_fragment_navigation(&frame.origin) {
            self.source.origin = frame.origin.clone();
        }
        match self.accept_frame(frame) {
            Ok(()) => {
                self.latest_scroll_metrics = Some(metrics);
                Ok(())
            }
            Err(error) => {
                self.source.origin = previous_origin;
                Err(error)
            }
        }
    }

    #[cfg(test)]
    pub(super) fn accept_interactive_frame(
        &mut self,
        frame: HtmlBrowserFrame,
    ) -> Result<(), HtmlBrowserError> {
        let previous_origin = self.source.origin.clone();
        if previous_origin.is_same_document_fragment_navigation(&frame.origin) {
            self.source.origin = frame.origin.clone();
        }
        match self.accept_frame(frame) {
            Ok(()) => Ok(()),
            Err(error) => {
                self.source.origin = previous_origin;
                Err(error)
            }
        }
    }
}
