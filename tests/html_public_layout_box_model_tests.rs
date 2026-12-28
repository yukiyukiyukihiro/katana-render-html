use super::*;

#[test]
fn public_in_flow_input_height_affects_line_box_but_absolute_input_does_not()
-> Result<(), Box<dyn std::error::Error>> {
    let in_flow = HtmlRuntime.open(
        HtmlBrowserSource::new(
            "<body style='margin:0'><div>label <input style='height:40px'></div><div style='height:300px'></div>",
            "https://example.test/input-line-box.html",
        )?,
        viewport()?,
    )?;
    let out_of_flow = HtmlRuntime.open(
        HtmlBrowserSource::new(
            "<body style='margin:0'><div>label <input style='height:40px;position:absolute'></div><div style='height:300px'></div>",
            "https://example.test/input-line-box.html",
        )?,
        viewport()?,
    )?;
    let in_flow_frame = in_flow
        .latest_frame()
        .ok_or("in-flow input frame missing")?;
    let out_of_flow_frame = out_of_flow
        .latest_frame()
        .ok_or("out-of-flow input frame missing")?;
    assert!(in_flow_frame.content_height > out_of_flow_frame.content_height);
    Ok(())
}

#[test]
fn invalid_border_styles_preserve_the_publicly_rendered_valid_border()
-> Result<(), Box<dyn std::error::Error>> {
    let baseline = "<body style='margin:0'><div style='width:120px;height:40px;border:3px solid #246;background:#def'>border</div>";
    let invalid = baseline.replace(
        "background:#def",
        "background:#def;border-style:invented;border-left-style:invented",
    );
    let valid_session = HtmlRuntime.open(
        HtmlBrowserSource::new(baseline, "https://example.test/border.html")?,
        viewport()?,
    )?;
    let invalid_session = HtmlRuntime.open(
        HtmlBrowserSource::new(invalid, "https://example.test/border.html")?,
        viewport()?,
    )?;
    let valid_frame = valid_session
        .latest_frame()
        .ok_or("valid border frame missing")?;
    let invalid_frame = invalid_session
        .latest_frame()
        .ok_or("invalid declaration frame missing")?;
    assert!(contains_rgb(valid_frame, [0x22, 0x44, 0x66]));
    assert!(contains_rgb(valid_frame, [0xdd, 0xee, 0xff]));
    assert_eq!(valid_frame.pixels, invalid_frame.pixels);
    Ok(())
}
