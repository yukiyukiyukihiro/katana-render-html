use super::{HtmlBrowserInput, HtmlBrowserSession};

pub(super) fn dispatch_primary_click(
    session: &mut HtmlBrowserSession,
    coordinate: f32,
) -> Result<(), String> {
    for input in [
        HtmlBrowserInput::PointerDown {
            x: coordinate,
            y: coordinate,
            button: 0,
        },
        HtmlBrowserInput::PointerUp {
            x: coordinate,
            y: coordinate,
            button: 0,
        },
    ] {
        session
            .dispatch_input(input)
            .map_err(|error| error.to_string())?;
    }
    Ok(())
}
