use super::super::super::types::ElementPositioningContext;
use super::support::*;
use crate::renderer::backends::html_document::HtmlDocument;

const TABLE_HTML: &str = "<table style='border-collapse:collapse;width:240px'>\
    <thead id='head'><tr id='head-row'><th id='head-cell'>Header</th><th id='head-cell-2'>Other</th></tr></thead>\
    <tbody id='empty'></tbody>\
    <tbody id='body-a'><tr id='body-row-a'><td id='body-cell-a'>One</td><td id='body-cell-a-2'>Two</td></tr>\
    <tr id='body-row-a-2'><td id='body-cell-a-3'>Three</td></tr></tbody>\
    <tbody id='body-b'><tr id='body-row-b'><td id='body-cell-b'>Two</td></tr></tbody>\
    <tfoot id='foot'><tr id='foot-row'><td id='foot-cell'>Footer</td></tr></tfoot>\
    </table>";

#[test]
fn table_bounds_helpers_report_missing_and_unpainted_elements() -> Result<(), String> {
    let html = "<table><tbody id='group'><tr><td id='visible'>A</td></tr></tbody></table><template id='unpainted'>B</template>";
    let mut document = HtmlDocument::parse(html);
    let group = table_element_id(&mut document, "group")?;
    let visible = table_element_id(&mut document, "visible")?;
    let unpainted = table_element_id(&mut document, "unpainted")?;
    let layout = render_table_html(html)?;
    assert_eq!(
        table_element_id(&mut document, "missing").err().as_deref(),
        Some("fixture element #missing is missing")
    );
    let expected = format!("table element bounds for node {unpainted} are missing");
    assert_eq!(
        table_bounds(&layout, unpainted).err().as_deref(),
        Some(expected.as_str())
    );
    assert_eq!(
        assert_table_union(&layout, group, &[]).err().as_deref(),
        Some("table union has no members")
    );
    for (union, members) in [
        (unpainted, &[visible][..]),
        (group, &[unpainted][..]),
        (group, &[visible, unpainted][..]),
    ] {
        let error = assert_table_union(&layout, union, members).err();
        assert_eq!(error.as_deref(), Some(expected.as_str()));
    }
    Ok(())
}

#[rstest::rstest]
#[case::cell(
    "<td id='omitted' style='display:none;width:200px;background:red'>Omitted</td>",
    "",
    ""
)]
#[case::header("<th id='omitted' class='hide'>Omitted</th>", "", "")]
#[case::row("", "<tr id='omitted' class='hide'><td>Omitted</td></tr>", "")]
#[case::group(
    "",
    "",
    "<tbody id='omitted' class='hide'><tr><td>Omitted</td></tr></tbody>"
)]
fn display_none_table_parts_do_not_change_rendering(
    #[case] cell: &str,
    #[case] row: &str,
    #[case] group: &str,
) -> Result<(), String> {
    let source = table_with_optional_parts(cell, row, group);
    let reference = render_table_html(&table_with_optional_parts("", "", ""))?;
    let actual = render_table_html(&source)?;
    assert_eq!(actual.svg, reference.svg);
    let mut document = HtmlDocument::parse(&source);
    assert!(table_bounds(&actual, table_element_id(&mut document, "omitted")?).is_err());
    Ok(())
}

fn table_with_optional_parts(cell: &str, row: &str, group: &str) -> String {
    format!(
        "<style>.hide {{ display:none }}</style><table style='width:240px'><tbody><tr>{cell}<td>A</td><td>B</td></tr>{row}</tbody>{group}</table>"
    )
}

#[path = "layout_table_bounds_keep_element_tests.rs"]
mod keep_element;
