use super::{session, test_error};
use crate::renderer::backends::html_interactive::raster_identity::RasterIdentity;
#[test]
fn identical_markup_with_changed_provenance_cannot_use_published_pixels() -> Result<(), String> {
    let mut session = session()?;
    let mut render = session.layout().map_err(test_error)?;
    let initial = RasterIdentity::capture(&render, 4);
    assert!(initial.is_some());
    assert_ne!(initial, RasterIdentity::capture(&render, 8));
    render
        .generated_clip_provenance
        .clips
        .push(crate::markdown::svg_rasterize::GeneratedClip {
            id: "test".into(),
            shape: "<rect/>".into(),
        });
    let clipped = RasterIdentity::capture(&render, 4);
    assert_ne!(initial, clipped);
    let _ = render
        .generated_html_text_provenance
        .record("<text x=\"0\">A</text>".into());
    assert_ne!(clipped, RasterIdentity::capture(&render, 4));
    render.svg = r#"<svg><image href="example.png"/></svg>"#.into();
    assert!(RasterIdentity::capture(&render, 4).is_none());
    Ok(())
}
