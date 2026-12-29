use super::*;

pub(super) fn dimension(value: Option<CssLength>, min_content: bool) -> Dimension {
    if min_content {
        Dimension::min_content()
    } else {
        match value {
            Some(CssLength::Px(value)) => Dimension::length(value),
            Some(CssLength::Percent(value)) => Dimension::percent(value),
            None => Dimension::auto(),
        }
    }
}

pub(super) fn block_dimension(
    override_value: Option<CssLength>,
    fallback: Option<f32>,
) -> Dimension {
    match override_value {
        Some(CssLength::Percent(value)) => Dimension::percent(value),
        Some(CssLength::Px(value)) => Dimension::length(value),
        None => fallback.map_or_else(Dimension::auto, Dimension::length),
    }
}

pub(super) fn length_percentage_auto(value: Option<CssLength>) -> LengthPercentageAuto {
    match value {
        Some(CssLength::Px(value)) => LengthPercentageAuto::length(value),
        Some(CssLength::Percent(value)) => LengthPercentageAuto::percent(value),
        None => LengthPercentageAuto::auto(),
    }
}

pub(super) fn block_length_percentage_auto(
    override_value: Option<CssLength>,
    fallback: Option<f32>,
) -> LengthPercentageAuto {
    match override_value {
        Some(CssLength::Percent(value)) => LengthPercentageAuto::percent(value),
        Some(CssLength::Px(value)) => LengthPercentageAuto::length(value),
        None => fallback.map_or_else(LengthPercentageAuto::auto, LengthPercentageAuto::length),
    }
}

pub(super) fn inset(
    value: Option<CssTaffyLengthAuto>,
    fallback: Option<f32>,
) -> LengthPercentageAuto {
    match value {
        Some(CssTaffyLengthAuto::Length(value)) => length_percentage_auto(Some(value)),
        Some(CssTaffyLengthAuto::Auto) => LengthPercentageAuto::auto(),
        None => fallback.map_or_else(LengthPercentageAuto::auto, LengthPercentageAuto::length),
    }
}

pub(super) fn margin(
    value: Option<CssTaffyLengthAuto>,
    fallback: f32,
    fallback_auto: bool,
) -> LengthPercentageAuto {
    match value {
        Some(CssTaffyLengthAuto::Length(value)) => length_percentage_auto(Some(value)),
        Some(CssTaffyLengthAuto::Auto) => LengthPercentageAuto::auto(),
        None if fallback_auto => LengthPercentageAuto::auto(),
        None => LengthPercentageAuto::length(fallback),
    }
}

pub(super) fn padding(value: Option<CssLength>, fallback: f32) -> LengthPercentage {
    match value {
        Some(CssLength::Px(value)) => LengthPercentage::length(value),
        Some(CssLength::Percent(value)) => LengthPercentage::percent(value),
        None => LengthPercentage::length(fallback),
    }
}
