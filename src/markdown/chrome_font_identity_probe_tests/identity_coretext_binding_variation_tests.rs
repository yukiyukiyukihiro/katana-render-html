use super::*;

#[test]
fn coretext_rejects_static_font_without_variable_weight_evidence() -> Result<(), String> {
    let (_temp, database, selected) = physical_font_fixture()?;
    let face = database.faces().next().ok_or("font face missing")?;
    let identity = super::super::super::face_identity(&database, face)?;
    let path = identity.path.clone();
    let error = super::super::resolve_file(&path, identity, &selected.post_script_name)
        .err()
        .ok_or("static font was accepted as a variable instance")?;
    assert!(matches!(
        error.as_str(),
        "CoreText returned no variation-axis inventory"
            | "exact CoreText descriptor exposes no variable weight axis"
    ));
    Ok(())
}

#[test]
fn coretext_binding_rejects_a_named_descriptor_without_a_physical_url() -> Result<(), String> {
    let (_temp, database, _) = physical_font_fixture()?;
    let face = database.faces().next().ok_or("font face missing")?;
    let identity = super::super::super::face_identity(&database, face)?;
    let name = "Krr-Unregistered-Descriptor-Without-A-Url";
    let descriptor = new_from_postscript_name(&CFString::new(name));
    assert_eq!(
        super::super::verify_descriptor_binding(&descriptor, &identity.path, &identity, name)
            .err()
            .as_deref(),
        Some("exact CoreText descriptor has no physical URL")
    );
    Ok(())
}

#[test]
fn coretext_binding_requires_matching_name_and_existing_file() -> Result<(), String> {
    let (_temp, database, selected) = physical_font_fixture()?;
    let face = database.faces().next().ok_or("font face missing")?;
    let identity = super::super::super::face_identity(&database, face)?;
    let descriptors = super::super::descriptors_from_url(&identity.path)?;
    let descriptor = descriptors
        .iter()
        .next()
        .ok_or("fixture descriptor missing")?;
    let verify = |name| {
        super::super::verify_descriptor_binding(&descriptor, &identity.path, &identity, name)
    };
    let expected_name = selected.post_script_name.as_str();
    assert_eq!(Path::new(&verify(expected_name)?), identity.path);
    assert_eq!(
        verify("krr-unmatched-postscript-name").err().as_deref(),
        Some(NAME_MISMATCH_ERROR)
    );
    fs::remove_file(&identity.path).map_err(|error| error.to_string())?;
    let error = verify(expected_name)
        .err()
        .ok_or("removed descriptor URL accepted")?;
    assert!(
        error.starts_with("canonicalize CoreText descriptor URL:"),
        "{error}"
    );
    Ok(())
}

#[test]
fn coretext_rejects_the_same_named_variable_face_in_distinct_files() -> Result<(), String> {
    let temp = TempDirectory::new()?;
    let first = temp.path().join("first-variable.ttf");
    let second = temp.path().join("second-variable.ttf");
    for path in [&first, &second] {
        fs::write(path, VARIABLE_FONT_BYTES).map_err(|error| error.to_string())?;
    }
    let mut database = Database::new();
    database
        .load_font_file(&first)
        .map_err(|error| error.to_string())?;
    let selected = selected_named_font(&database, &first)?;
    let control = resolve_font(&database, &selected)?;
    assert_eq!(
        control.identity.path,
        fs::canonicalize(&first).map_err(|error| error.to_string())?
    );

    database
        .load_font_file(&second)
        .map_err(|error| error.to_string())?;
    assert_eq!(
        resolve_font(&database, &selected).err().as_deref(),
        Some("multiple URL-bound CoreText physical face matches are ambiguous")
    );
    Ok(())
}
