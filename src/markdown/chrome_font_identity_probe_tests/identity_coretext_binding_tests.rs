use super::super::super::test_support::{TempDirectory, physical_font_fixture};
use super::super::PhysicalFace;
use super::{SelectedFont, resolve_font};
use core_foundation::{base::CFType, dictionary::CFDictionary, string::CFString};
use core_text::font_descriptor::{new_from_attributes, new_from_postscript_name};
use resvg::usvg::fontdb::Database;
use std::{fs, path::Path};

const FONT_BYTES: &[u8] = katana_svg_engine::test_support::NOTO_SANS_REGULAR_FIXTURE;
const VARIABLE_FONT_BYTES: &[u8] = katana_svg_engine::test_support::ROBOTO_FLEX_SUBSET_FIXTURE;
const WEIGHT_AXIS: u32 = u32::from_be_bytes(*b"wght");
const BOLD_WEIGHT: f64 = 700.0;
const PATH_MISMATCH_ERROR: &str = "exact CoreText descriptor URL differs from its query file";
const IDENTITY_MISMATCH_ERROR: &str =
    "physical candidate changed before CoreText descriptor lookup";
const NAME_MISMATCH_ERROR: &str = "CoreText descriptor PostScript name differs from CDP";

#[test]
fn coretext_descriptor_path_must_match_the_real_query_font() -> Result<(), String> {
    let temp = TempDirectory::new()?;
    let query_path = temp.path().join("query.ttf");
    let other_path = temp.path().join("other.ttf");
    fs::write(&query_path, FONT_BYTES).map_err(|error| error.to_string())?;
    fs::write(&other_path, FONT_BYTES).map_err(|error| error.to_string())?;
    let (canonical, file_sha256, _) = super::super::physical_file(&query_path)?;
    let identity = PhysicalFace {
        path: canonical,
        face_index: 0,
        file_sha256,
    };

    assert_eq!(
        super::verify_descriptor_path(&query_path, &identity.path, &identity),
        Ok(())
    );
    assert_eq!(
        super::verify_descriptor_path(&other_path, &identity.path, &identity)
            .err()
            .as_deref(),
        Some(PATH_MISMATCH_ERROR)
    );
    Ok(())
}

#[test]
fn coretext_default_descriptor_url_must_match_query_file() -> Result<(), String> {
    let (_temp, database, selected) = physical_font_fixture()?;
    let face = database
        .faces()
        .next()
        .ok_or("fontdb did not load the real font")?;
    let identity = super::super::face_identity(&database, face)?;
    let attributes: CFDictionary<CFString, CFType> = CFDictionary::from_CFType_pairs(&[]);
    let descriptor = new_from_attributes(&attributes);
    let descriptor_path = descriptor
        .font_path()
        .ok_or("CoreText did not provide its default descriptor URL")?;
    let canonical_descriptor_path =
        fs::canonicalize(&descriptor_path).map_err(|error| error.to_string())?;

    assert_ne!(canonical_descriptor_path.as_path(), identity.path.as_path());

    assert_eq!(
        super::verify_descriptor_binding(
            &descriptor,
            &identity.path,
            &identity,
            &selected.post_script_name,
        )
        .err()
        .as_deref(),
        Some(PATH_MISMATCH_ERROR)
    );
    Ok(())
}

#[path = "identity_coretext_binding_lookup_errors_tests.rs"]
mod lookup_errors;

#[path = "identity_coretext_binding_variation_tests.rs"]
mod variation;

fn selected_named_font(database: &Database, path: &Path) -> Result<SelectedFont, String> {
    let family_name = database
        .faces()
        .next()
        .and_then(|face| face.families.first())
        .map(|(name, _)| name.clone())
        .ok_or("variable font family missing")?;
    Ok(SelectedFont {
        family_name,
        post_script_name: named_bold_face(path)?,
        glyph_count: 1,
        is_custom_font: false,
    })
}

fn named_bold_face(path: &Path) -> Result<String, String> {
    let url_path = path.to_str().ok_or("fixture path must be UTF-8")?;
    let descriptors = super::descriptors_from_url(path)?;
    descriptors
        .iter()
        .find_map(|descriptor| {
            let evidence = super::variations::evidence(url_path, &descriptor).ok()?;
            evidence
                .variation_coordinates
                .iter()
                .any(|coordinate| {
                    coordinate.identifier == WEIGHT_AXIS && coordinate.value == BOLD_WEIGHT
                })
                .then_some(evidence.post_script_name)
        })
        .ok_or_else(|| "CoreText bold instance missing from bundled font".to_owned())
}
