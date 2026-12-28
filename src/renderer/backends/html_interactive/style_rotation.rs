use crate::renderer::backends::html_interactive::parse_layout_value;
const DEFAULT_ROTATION_DEGREES_PER_TURN: f32 = 360.0;

pub(super) fn css_rotation_degrees(value: &str) -> Option<f32> {
    let value = value
        .strip_prefix("rotate(")?
        .strip_suffix(')')?
        .trim()
        .to_ascii_lowercase();
    let rotation = if let Some(degrees) = value.strip_suffix("deg") {
        parse_layout_value::<f32>(degrees.trim())?
    } else if let Some(turns) = value.strip_suffix("turn") {
        parse_layout_value::<f32>(turns.trim())? * DEFAULT_ROTATION_DEGREES_PER_TURN
    } else {
        let radians = value.strip_suffix("rad")?;
        parse_layout_value::<f32>(radians.trim())?.to_degrees()
    };
    rotation.is_finite().then_some(rotation)
}

pub(super) fn css_identity_transform(value: &str) -> bool {
    let value = value.trim();
    ["translateX", "translateY"].iter().any(|name| {
        css_transform_argument(value, name)
            .is_some_and(|argument| css_zero_translate_component(argument, true))
    }) || css_transform_argument(value, "translateZ")
        .is_some_and(|argument| css_zero_translate_component(argument, false))
}

fn css_transform_argument<'a>(value: &'a str, name: &str) -> Option<&'a str> {
    let (function, argument) = value.strip_suffix(')')?.split_once('(')?;
    function.eq_ignore_ascii_case(name).then_some(argument)
}

fn css_zero_translate_component(value: &str, percentage_allowed: bool) -> bool {
    let value = value.trim().to_ascii_lowercase();
    let value = ["vmin", "vmax", "rem", "px", "em", "vw", "vh"]
        .iter()
        .find_map(|unit| value.strip_suffix(unit))
        .or_else(|| {
            percentage_allowed
                .then(|| value.strip_suffix('%'))
                .flatten()
        })
        .unwrap_or(&value);
    parse_layout_value::<f32>(value.trim())
        .is_some_and(|component| component.is_finite() && component == 0.0)
}
