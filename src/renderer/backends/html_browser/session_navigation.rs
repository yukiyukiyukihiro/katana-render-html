use super::*;

impl HtmlBrowserSession {
    pub(crate) fn start_in_process(
        source: HtmlBrowserSource,
        viewport: HtmlBrowserViewport,
    ) -> Result<Self, HtmlBrowserError> {
        Self::new(source, viewport)
    }

    pub fn navigate(&mut self, navigation: HtmlBrowserNavigation) -> Result<(), HtmlBrowserError> {
        self.ensure_active()?;
        navigation.source.validate()?;
        self.source = navigation.source;
        self.latest_frame = None;
        self.latest_scroll_metrics = None;
        self.frame_update_pending = false;
        self.pending_navigation = None;
        /* WHY: A replacement session must be the sole owner of its V8 isolate. */
        self.interactive = None;
        let result = (|| {
            self.interactive = Some(HtmlInteractiveSession::start(
                self.source.clone(),
                self.viewport,
            )?);
            self.sync_interactive_state()
        })();
        self.close_on_failure(result)
    }

    /// ビューポートを変更して、新しいフレーム状態を公開する。
    ///
    /// 有効なビューポートで描画または同期が失敗した場合、古いフレームと入力状態の
    /// 不一致を避けるためセッションを閉じる。無効なビューポートは変更せず、Activeを保つ。
    pub fn resize(&mut self, viewport: HtmlBrowserViewport) -> Result<(), HtmlBrowserError> {
        self.ensure_active()?;
        viewport.validate()?;
        self.resize_or_close_on_failure(viewport)
    }

    pub fn refresh_frame(&mut self) -> Result<(), HtmlBrowserError> {
        self.ensure_active()?;
        let interactive = self
            .interactive
            .as_mut()
            .ok_or(HtmlBrowserError::RuntimeNotStarted)?;
        if let Some(frame) = self.latest_frame.as_mut() {
            if interactive.refresh_preserving_frame(frame)? {
                self.latest_scroll_metrics = interactive.latest_scroll_metrics().copied();
                self.frame_update_pending = true;
                if let Some(navigation) = interactive.take_navigation() {
                    self.pending_navigation = Some(navigation);
                }
                return Ok(());
            }
        } else {
            interactive.refresh_frame()?;
        }
        self.sync_interactive_state()
    }
}
