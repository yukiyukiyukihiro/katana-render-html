use super::*;

#[test]
fn coordinate_pairs_parse_real_corefoundation_values_and_reject_bad_types() {
    let cases = [
        (CoordinateEntry::Valid, None),
        (
            CoordinateEntry::WrongKeyType,
            Some(INVALID_IDENTIFIER_ERROR),
        ),
        (
            CoordinateEntry::WrongValueType,
            Some(INVALID_COORDINATE_ERROR),
        ),
        (
            CoordinateEntry::NonFiniteValue,
            Some(INVALID_COORDINATE_ERROR),
        ),
    ];
    for (entry, expected_error) in cases {
        assert_coordinate_entry(entry, expected_error);
    }
}

#[test]
fn coordinates_sort_multiple_real_corefoundation_values() -> Result<(), String> {
    use core_text::font_descriptor::new_from_attributes;

    let width_axis = u32::from_be_bytes(*b"wdth");
    let weight_key = CFNumber::from(i64::from(WEIGHT_AXIS));
    let width_key = CFNumber::from(i64::from(width_axis));
    let weight_value = CFNumber::from(WEIGHT.value);
    let width_value = CFNumber::from(AXIS.minimum_value);
    let coordinates = CFDictionary::from_CFType_pairs(&[
        (width_key.as_CFType(), width_value.as_CFType()),
        (weight_key.as_CFType(), weight_value.as_CFType()),
    ]);
    let attributes = CFDictionary::from_CFType_pairs(&[(
        super::super::variation_attribute_key(),
        coordinates.as_CFType(),
    )]);
    let descriptor = new_from_attributes(&attributes);

    let parsed = super::super::coordinates(&descriptor)?;
    assert_eq!(
        parsed
            .iter()
            .map(|coordinate| coordinate.identifier)
            .collect::<Vec<_>>(),
        [width_axis, WEIGHT_AXIS]
    );
    Ok(())
}

#[test]
fn coordinate_parser_rejects_null_dictionary_entries_before_dereferencing() {
    let coordinate = CFNumber::from(WEIGHT.value);
    for null_key in [true, false] {
        let key = CFNumber::from(i64::from(WEIGHT_AXIS));
        let key_pointer = if null_key {
            std::ptr::null()
        } else {
            key.as_CFTypeRef()
        };
        let value_pointer = if null_key {
            coordinate.as_CFTypeRef()
        } else {
            std::ptr::null()
        };
        assert_eq!(
            parse_coordinate(key_pointer, value_pointer)
                .err()
                .as_deref(),
            Some(NULL_ENTRY_ERROR)
        );
    }
}

#[derive(Clone, Copy)]
enum CoordinateEntry {
    Valid,
    WrongKeyType,
    WrongValueType,
    NonFiniteValue,
}

fn assert_coordinate_entry(entry: CoordinateEntry, expected_error: Option<&str>) {
    let number_key = CFNumber::from(i64::from(WEIGHT_AXIS));
    let number_value = CFNumber::from(WEIGHT.value);
    let non_finite = CFNumber::from(f64::NAN);
    let text = CFString::new("not a CoreText number");
    let (key, value): (CFType, CFType) = match entry {
        CoordinateEntry::Valid => (number_key.as_CFType(), number_value.as_CFType()),
        CoordinateEntry::WrongKeyType => (text.as_CFType(), number_value.as_CFType()),
        CoordinateEntry::WrongValueType => (number_key.as_CFType(), text.as_CFType()),
        CoordinateEntry::NonFiniteValue => (number_key.as_CFType(), non_finite.as_CFType()),
    };
    let dictionary = CFDictionary::from_CFType_pairs(&[(key, value)]).into_untyped();
    let parsed = coordinate_pairs(&dictionary);
    assert_eq!(parsed.as_ref().err().map(String::as_str), expected_error);
    if expected_error.is_none() {
        assert_eq!(parsed.ok().as_deref(), Some(&[WEIGHT][..]));
    }
}
