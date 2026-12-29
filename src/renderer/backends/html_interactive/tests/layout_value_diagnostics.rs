use super::parse_layout_value;
use crate::renderer::backends::html_diagnostic_test_support::EventCapture;
use tracing::field::{Field, Visit};

#[derive(Default)]
struct InvalidValue {
    value_type: String,
    error: String,
    message: String,
}

impl Visit for InvalidValue {
    fn record_str(&mut self, field: &Field, value: &str) {
        if field.name() == "value_type" {
            self.value_type = value.to_owned();
        }
    }

    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        match field.name() {
            "message" => self.message = format!("{value:?}"),
            "error" => self.error = format!("{value:?}"),
            _ => {}
        }
    }
}

#[test]
fn only_failed_layout_parsing_reports_the_value_type_and_error() -> Result<(), String> {
    let capture = EventCapture::<InvalidValue>::new(
        |meta| meta.is_event() && *meta.level() == tracing::Level::TRACE,
        true,
    );
    tracing::subscriber::with_default(capture.clone(), || {
        assert_eq!(parse_layout_value::<f32>("12.5"), Some(12.5));
        assert_eq!(parse_layout_value::<f32>("bad"), None);
    });
    let events = capture.events.lock().map_err(|error| error.to_string())?;
    let [invalid] = events.as_slice() else {
        return Err("expected one layout parse failure".to_owned());
    };
    assert_eq!(invalid.message, "invalid layout value");
    assert_eq!(invalid.value_type, "f32");
    assert!(!invalid.error.is_empty());
    Ok(())
}
