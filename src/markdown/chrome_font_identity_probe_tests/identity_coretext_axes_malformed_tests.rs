use super::*;

#[test]
fn axis_identifier_preserves_u32_endpoints_in_both_cfnumber_encodings() {
    for identifier in [u32::MIN, u32::MAX] {
        for number in [
            CFNumber::from(i64::from(identifier)),
            CFNumber::from(f64::from(identifier)),
        ] {
            assert_eq!(number_to_identifier(&number), Ok(identifier));
        }
    }
}

#[test]
fn parse_axes_rejects_malformed_real_corefoundation_dictionaries() {
    for (case, expected_error) in MALFORMED_AXIS_CASES {
        let axes = case_axes(case);
        let result = parse_axes(&axes);
        assert_eq!(result.err().as_deref(), expected_error, "{case:?}");
    }
}

#[test]
fn parse_axes_rejects_a_maximum_that_corefoundation_cannot_convert() {
    let maximum = CFNumber::from(i64::MIN + 1);
    let axes = CFArray::from_CFTypes(&[axis_dictionary(
        AXIS_IDENTIFIER,
        WEIGHT_AXIS_MINIMUM,
        Some(maximum.as_CFType()),
        WEIGHT_AXIS_DEFAULT,
    )]);
    assert_eq!(
        parse_axes(&axes).err().as_deref(),
        Some("CoreText returned an invalid variation-axis maximum")
    );
}

#[test]
fn parse_axes_rejects_each_missing_required_axis_attribute() {
    let attributes = [
        (AXIS_IDENTIFIER_ATTRIBUTE, AXIS_IDENTIFIER),
        (AXIS_MINIMUM_ATTRIBUTE, WEIGHT_AXIS_MINIMUM),
        (AXIS_MAXIMUM_ATTRIBUTE, WEIGHT_AXIS_MAXIMUM),
        (AXIS_DEFAULT_ATTRIBUTE, WEIGHT_AXIS_DEFAULT),
    ];
    for missing in [
        AXIS_IDENTIFIER_ATTRIBUTE,
        AXIS_MINIMUM_ATTRIBUTE,
        AXIS_MAXIMUM_ATTRIBUTE,
        AXIS_DEFAULT_ATTRIBUTE,
    ] {
        let pairs = attributes
            .iter()
            .filter(|(name, _)| *name != missing)
            .map(|(name, value)| (CFString::new(name), number(*value)))
            .collect::<Vec<_>>();
        let axes = CFArray::from_CFTypes(&[CFDictionary::from_CFType_pairs(&pairs)]);
        assert_eq!(
            parse_axes(&axes).err(),
            Some(format!(
                "CoreText variation axis is missing numeric {missing}"
            ))
        );
    }
}
