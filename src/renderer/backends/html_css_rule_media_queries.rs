pub(super) fn media_query_matches(query: &str, viewport_width: f32) -> bool {
    query.split(',').any(|alternative| {
        let normalized = alternative.trim().to_ascii_lowercase();
        if normalized.contains("print") || normalized.contains("not screen") {
            return false;
        }
        media_width(&normalized, "min-width").is_none_or(|minimum| viewport_width >= minimum)
            && media_width(&normalized, "max-width").is_none_or(|maximum| viewport_width <= maximum)
    })
}

fn media_width(query: &str, feature: &str) -> Option<f32> {
    let start = query.find(feature)? + feature.len();
    let value = query[start..].trim_start().strip_prefix(':')?.trim_start();
    let value = value.split(')').next()?.trim().strip_suffix("px")?.trim();
    match value.parse() {
        Ok(parsed) => Some(parsed),
        Err(error) => {
            tracing::debug!(?error, "invalid media width");
            None
        }
    }
}
