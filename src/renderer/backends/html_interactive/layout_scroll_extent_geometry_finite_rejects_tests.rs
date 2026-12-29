use super::*;

#[test]
fn viewport_and_clip_non_finite_geometry_return_exact_error() {
    let valid_clip = clip(10.0, 8.0);
    let mut invalid_viewport = viewport(0.0, 0.0, 4.0, 4.0);
    invalid_viewport[2].0 = f64::INFINITY;
    assert_eq!(
        polygon::clip_viewport_polygon(&valid_clip, &invalid_viewport)
            .err()
            .as_deref(),
        Some(NON_FINITE_GEOMETRY_ERROR)
    );

    let mut invalid_clip = valid_clip;
    invalid_clip.transformed_corners[1].1 = f32::NAN;
    assert_eq!(
        polygon::clip_polygon(&invalid_clip).err().as_deref(),
        Some(NON_FINITE_GEOMETRY_ERROR)
    );
    assert_eq!(
        polygon::clip_viewport_polygon(&invalid_clip, &viewport(0.0, 0.0, 4.0, 4.0))
            .err()
            .as_deref(),
        Some(NON_FINITE_GEOMETRY_ERROR)
    );
}

#[test]
fn plane_clipping_clears_empty_output_and_rejects_non_finite_distance() {
    let mut output = vec![(2.0, 3.0)];
    assert_eq!(
        plane::clip_plane(&[], &mut output, (0.0, 0.0), (1.0, 0.0), 0.0, true),
        Ok(())
    );
    assert!(output.is_empty());

    let input = [(1.0, 1.0)];
    assert_eq!(
        plane::clip_plane(
            &input,
            &mut output,
            (0.0, 0.0),
            (1.0, 0.0),
            f64::INFINITY,
            true
        )
        .err()
        .as_deref(),
        Some(NON_FINITE_GEOMETRY_ERROR)
    );
}

#[test]
fn plane_clipping_rejects_nonfinite_distances_and_overflowing_intersections() {
    let cases: &[&[Point]] = &[
        &[(0.0, f64::NAN), (1.0, 1.0)],
        &[(0.0, 1.0), (1.0, f64::INFINITY)],
        &[(f64::MAX, 1.0), (-f64::MAX, -1.0)],
    ];
    for input in cases {
        let mut output = Vec::new();
        assert_eq!(
            plane::clip_plane(input, &mut output, (0.0, 0.0), (0.0, 1.0), 0.0, true)
                .err()
                .as_deref(),
            Some(NON_FINITE_GEOMETRY_ERROR)
        );
    }
}

#[test]
fn axis_aligned_extent_accepts_finite_degenerate_and_rejects_empty_or_invalid_bounds() {
    const OVERFLOW_COORDINATE: f64 = f64::MAX;
    const DEGENERATE_SINGLETON: [(f64, f64); 1] = [(7.0, 11.0)];
    assert_eq!(
        axis_aligned::polygon_right_bottom(&DEGENERATE_SINGLETON),
        Ok(None)
    );
    let invalid_polygons: [(&str, &[Point]); 2] = [
        ("empty", &[]),
        ("overflow", &[(OVERFLOW_COORDINATE, 1.0), (1.0, 2.0)]),
    ];
    for (case, points) in invalid_polygons {
        assert_eq!(
            axis_aligned::polygon_right_bottom(points).err().as_deref(),
            Some(NON_FINITE_GEOMETRY_ERROR),
            "{case} polygon"
        );
    }

    let invalid_corners = [(0.0, 0.0), (f32::NAN, 0.0), (1.0, 1.0), (0.0, 1.0)];
    assert_eq!(
        axis_aligned::bounds(&invalid_corners).err().as_deref(),
        Some(NON_FINITE_GEOMETRY_ERROR)
    );
}

#[test]
fn polygon_right_bottom_returns_finite_extrema_for_unordered_points() {
    let cases = [
        (
            "positive rectangle",
            &[(1.25, 4.5), (8.75, 4.5), (8.75, 11.25), (1.25, 11.25)][..],
            Some((8.75, 11.25)),
        ),
        (
            "negative rectangle",
            &[(-12.5, -8.25), (-4.75, -1.5), (-12.5, -1.5), (-4.75, -8.25)][..],
            Some((-4.75, -1.5)),
        ),
    ];

    for (name, polygon, expected) in cases {
        assert_eq!(
            axis_aligned::polygon_right_bottom(polygon),
            Ok(expected),
            "{name} extrema"
        );
    }
}

#[test]
fn disjoint_axis_aligned_clip_has_no_visible_extent() -> Result<(), String> {
    let mut renderer = owner_renderer();
    renderer.element_boxes[0].transformed_corners =
        [(0.0, 0.0), (10.0, 0.0), (10.0, 8.0), (0.0, 8.0)];
    renderer.element_boxes[0].overflow_clip_axes = (true, true);
    let subject = [(20.0, 30.0), (25.0, 30.0), (25.0, 37.0), (20.0, 37.0)];
    let indices = HashMap::from([(1, 0)]);

    assert_eq!(
        super::super::visible_extent(
            &subject,
            &[clip(10.0, 8.0)],
            &renderer.element_boxes,
            &indices,
            &mut PolygonScratch::default(),
        ),
        Ok(None)
    );
    Ok(())
}
