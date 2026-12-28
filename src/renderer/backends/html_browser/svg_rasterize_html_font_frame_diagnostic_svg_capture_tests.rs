use super::*;

pub(super) fn save_svg_capture(
    request: &Request,
    audit: &serde_json::Value,
) -> Result<SvgCapture, String> {
    let (render_input, render_input_sha, render_input_paint_call) = root_render_input(audit)?;
    let (resolved_svg, resolved_svg_sha) = root_resolved_svg(audit)?;
    write_fresh(
        &request.output.join("render-input.svg"),
        render_input.as_bytes(),
    )?;
    write_fresh(
        &request.output.join("resolved-svg.svg"),
        resolved_svg.as_bytes(),
    )?;
    Ok(SvgCapture {
        render_input_sha,
        render_input_paint_call,
        resolved_svg_sha,
    })
}

fn root_resolved_svg(audit: &serde_json::Value) -> Result<(String, String), String> {
    let root = root_tree(audit)?;
    root_svg_field(
        root,
        "resolvedSvg",
        "resolvedSvgSha256",
        "root resolved SVG",
    )
}

fn root_render_input(audit: &serde_json::Value) -> Result<(String, String, u64), String> {
    let root = root_tree(audit)?;
    let (source, source_sha) = root_svg_field(
        root,
        "sourceSvg",
        "sourceSvgSha256",
        "root render input source",
    )?;
    let paint_call = root["paintCall"]
        .as_u64()
        .ok_or("root render input paint call is absent")?;
    Ok((source, source_sha, paint_call))
}

fn root_tree(audit: &serde_json::Value) -> Result<&serde_json::Value, String> {
    audit["finalGlyphTrees"]
        .as_array()
        .ok_or("final glyph tree evidence is absent")?
        .iter()
        .rev()
        .find(|tree| tree["treePath"] == "root")
        .ok_or_else(|| "root final glyph tree evidence is absent".to_owned())
}

fn root_svg_field(
    root: &serde_json::Value,
    svg_field: &str,
    sha_field: &str,
    label: &str,
) -> Result<(String, String), String> {
    let svg = root[svg_field]
        .as_str()
        .ok_or_else(|| format!("{} SVG is absent", label))?;
    let sha = ProbeIo::sha256(svg.as_bytes());
    if root[sha_field] != sha {
        return Err(format!("{} SVG SHA differs from audit", label));
    }
    Ok((svg.to_owned(), sha))
}
