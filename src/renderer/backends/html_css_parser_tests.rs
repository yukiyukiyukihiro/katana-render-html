use super::{consume_source, declarations, rules};

#[test]
fn parser_skips_empty_rules_and_returns_no_declarations() {
    let stylesheet = "div {} .box { color: red; }\n";
    let parsed = rules(stylesheet);

    assert_eq!(parsed.len(), 1);
    assert_eq!(parsed[0].declarations.len(), 1);
    assert_eq!(parsed[0].declarations[0].name, "color");
}

#[test]
fn parser_skips_unsupported_at_rules() {
    let parsed = rules("@font-face { font-family: OpenSans; } .card { width: 10px; }");

    assert_eq!(parsed.len(), 1);
    assert_eq!(parsed[0].declarations[0].name, "width");
}

#[test]
fn parser_collects_declarations() {
    let declarations = declarations("margin: 4px; color: red;");

    let names = declarations
        .iter()
        .map(|declaration| declaration.name.as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        names,
        vec![
            "margin-top",
            "margin-right",
            "margin-bottom",
            "margin-left",
            "color"
        ]
    );
    assert!(
        declarations
            .iter()
            .all(|declaration| !declaration.important)
    );
}

#[test]
fn parser_nested_tokens_are_consumed_in_source_slice() {
    let mut parser = cssparser::Parser::new("func(a(b(c)));");
    let source = consume_source(&mut parser);

    assert_eq!(source, "func(a(b(c)));");
}
