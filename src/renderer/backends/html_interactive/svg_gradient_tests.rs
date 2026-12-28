use super::LinearGradient;

#[test]
fn gradient_parser_rejects_invalid_function_and_stop_counts() {
    assert!(LinearGradient::parse("radial-gradient(red, blue)").is_none());
    assert!(LinearGradient::parse("linear-gradient(to right, red)").is_none());
}

#[test]
fn gradient_parser_rejects_non_finite_and_multi_token_offsets() {
    assert!(LinearGradient::parse("linear-gradient(red NaN%, blue)").is_none());
    assert!(LinearGradient::parse("linear-gradient(red 10% extra, blue)").is_none());
}

#[test]
fn horizontal_gradient_projects_the_box_corners() {
    let projected = LinearGradient::parse("linear-gradient(90deg, red, blue)").map(|gradient| {
        let (x1, y1, x2, y2) = gradient.line((10.0, 20.0, 200.0, 100.0));
        assert!((x1 - 10.0).abs() < 0.001, "{x1}");
        assert!((y1 - 70.0).abs() < 0.001, "{y1}");
        assert!((x2 - 210.0).abs() < 0.001, "{x2}");
        assert!((y2 - 70.0).abs() < 0.001, "{y2}");
    });
    assert!(projected.is_some());
}

#[test]
fn diagonal_gradient_projects_the_box_corners() {
    let projected = LinearGradient::parse("linear-gradient(155deg, red, blue)").map(|gradient| {
        let (x1, y1, x2, y2) = gradient.line((0.0, 0.0, 200.0, 100.0));
        assert!((x1 - 62.99).abs() < 0.02, "{x1}");
        assert!((y1 + 29.38).abs() < 0.02, "{y1}");
        assert!((x2 - 137.01).abs() < 0.02, "{x2}");
        assert!((y2 - 129.38).abs() < 0.02, "{y2}");
    });
    assert!(projected.is_some());
}
