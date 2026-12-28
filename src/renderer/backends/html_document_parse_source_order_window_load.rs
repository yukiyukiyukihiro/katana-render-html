use super::*;

pub(super) fn window_load_handler_source(tag: &Tag) -> Option<String> {
    let name = tag.name.to_string();
    if !name.eq_ignore_ascii_case("body") && !name.eq_ignore_ascii_case("frameset") {
        return None;
    }
    tag.attrs
        .iter()
        .find(|attribute| {
            attribute
                .name
                .local
                .to_string()
                .eq_ignore_ascii_case("onload")
        })
        .map(|attribute| attribute.value.to_string())
}
