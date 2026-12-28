use super::TextMeasurementKey;
use crate::markdown::svg_rasterize::HtmlTextMeasurementTokenKey;
use std::collections::HashMap;

const MAX_PERSISTENT_WIDTHS: usize = 4096;

#[derive(Clone, Eq, Hash, PartialEq)]
pub(super) struct PersistentTextWidthKey {
    measurement: TextMeasurementKey,
    token: HtmlTextMeasurementTokenKey,
}

impl PersistentTextWidthKey {
    pub(super) fn new(measurement: TextMeasurementKey, token: HtmlTextMeasurementTokenKey) -> Self {
        Self { measurement, token }
    }
}

#[derive(Default)]
pub(super) struct PersistentTextWidthCache {
    values: HashMap<TextMeasurementKey, (HtmlTextMeasurementTokenKey, f32)>,
}

impl PersistentTextWidthCache {
    pub(super) fn get(&self, key: &PersistentTextWidthKey) -> Option<f32> {
        let (token, width) = self.values.get(&key.measurement)?;
        (token == &key.token).then_some(*width)
    }

    pub(super) fn insert(&mut self, key: PersistentTextWidthKey, width: f32) {
        if self.values.len() >= MAX_PERSISTENT_WIDTHS
            && !self.values.contains_key(&key.measurement)
            && let Some(evicted) = self.values.keys().next().cloned()
        {
            self.values.remove(&evicted);
        }
        /* WHY: 同じ文字列とスタイルに対し、旧書体の測定結果を世代数だけ残さない。 */
        self.values.insert(key.measurement, (key.token, width));
    }

    #[cfg(test)]
    pub(super) fn len(&self) -> usize {
        self.values.len()
    }

    #[cfg(test)]
    pub(super) fn clear_for_test(&mut self) {
        self.values.clear();
    }
}
