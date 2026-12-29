use super::{CssDeclaration, CssRule, declarations_for};
use crate::css_parser_shared::CssParserShared;
use crate::renderer::backends::html_css_selector::CssSelector;
use cssparser::{
    AtRuleParser, BasicParseErrorKind, CowRcStr, DeclarationParser, ParseError, Parser,
    ParserState, QualifiedRuleParser, RuleBodyItemParser, RuleBodyParser, StyleSheetParser,
};

#[path = "html_css_parser_value.rs"]
mod value;
use value::{normalized_property_name, parse_declaration_value};

pub(super) fn rules(source: &str) -> Vec<CssRule> {
    let mut input = Parser::new(source);
    parse_stylesheet(&mut input, Vec::new())
}

pub(super) fn declarations(source: &str) -> Vec<CssDeclaration> {
    let mut input = Parser::new(source);
    parse_declaration_body(&mut input)
}

fn parse_stylesheet<'i>(input: &mut Parser<'i>, media: Vec<String>) -> Vec<CssRule> {
    let mut parser = StylesheetRuleParser { media };
    StyleSheetParser::new(input, &mut parser)
        .filter_map(|result| match result {
            Ok(rules) => Some(rules),
            Err(error) => {
                tracing::debug!(?error, "invalid stylesheet rule");
                None
            }
        })
        .flatten()
        .collect()
}

struct StylesheetRuleParser {
    media: Vec<String>,
}

impl<'i> QualifiedRuleParser<'i> for StylesheetRuleParser {
    type Prelude = Vec<CssSelector>;
    type QualifiedRule = Vec<CssRule>;
    type Error = ();

    fn parse_prelude(
        &mut self,
        input: &mut Parser<'i>,
    ) -> Result<Self::Prelude, ParseError<Self::Error>> {
        input.parse_comma_separated(|selector| {
            let source = consume_source(selector);
            CssSelector::parse(source.trim()).ok_or_else(|| ParseError::custom(()))
        })
    }

    fn parse_block(
        &mut self,
        selectors: Self::Prelude,
        _start: &ParserState,
        input: &mut Parser<'i>,
    ) -> Result<Self::QualifiedRule, ParseError<Self::Error>> {
        let declarations = parse_declaration_body(input);
        if selectors.is_empty() || declarations.is_empty() {
            return Ok(Vec::new());
        }
        Ok(vec![CssRule {
            user_agent: false,
            selectors,
            declarations,
            media: self.media.clone(),
        }])
    }
}

impl<'i> AtRuleParser<'i> for StylesheetRuleParser {
    type Prelude = String;
    type AtRule = Vec<CssRule>;
    type Error = ();

    fn parse_prelude(
        &mut self,
        name: CowRcStr<'i>,
        input: &mut Parser<'i>,
    ) -> Result<Self::Prelude, ParseError<Self::Error>> {
        if !name.eq_ignore_ascii_case("media") {
            return Err(ParseError::from_basic_kind(
                BasicParseErrorKind::AtRuleInvalid,
            ));
        }
        Ok(consume_source(input).trim().to_string())
    }

    fn parse_block(
        &mut self,
        query: Self::Prelude,
        _start: &ParserState,
        input: &mut Parser<'i>,
    ) -> Result<Self::AtRule, ParseError<Self::Error>> {
        let mut media = self.media.clone();
        media.push(query);
        Ok(parse_stylesheet(input, media))
    }
}

fn parse_declaration_body<'i>(input: &mut Parser<'i>) -> Vec<CssDeclaration> {
    let mut parser = CssDeclarationParser;
    RuleBodyParser::new(input, &mut parser)
        .filter_map(|result| match result {
            Ok(declarations) => Some(declarations),
            Err(error) => {
                tracing::debug!(?error, "invalid CSS declaration");
                None
            }
        })
        .flatten()
        .collect()
}

struct CssDeclarationParser;

impl<'i> DeclarationParser<'i> for CssDeclarationParser {
    type Declaration = Vec<CssDeclaration>;
    type Error = ();

    fn parse_value(
        &mut self,
        name: CowRcStr<'i>,
        input: &mut Parser<'i>,
        _declaration_start: &ParserState,
    ) -> Result<Self::Declaration, ParseError<Self::Error>> {
        let (value, important) = parse_declaration_value(input)?;
        let name = normalized_property_name(name);
        Ok(declarations_for(name, value, important))
    }
}

impl<'i> AtRuleParser<'i> for CssDeclarationParser {
    type Prelude = ();
    type AtRule = Vec<CssDeclaration>;
    type Error = ();
}

impl<'i> QualifiedRuleParser<'i> for CssDeclarationParser {
    type Prelude = ();
    type QualifiedRule = Vec<CssDeclaration>;
    type Error = ();
}

impl RuleBodyItemParser<'_, Vec<CssDeclaration>, ()> for CssDeclarationParser {
    fn parse_declarations(&self) -> bool {
        true
    }

    fn parse_qualified(&self) -> bool {
        false
    }
}

fn consume_source<'i>(input: &mut Parser<'i>) -> &'i str {
    let start = input.position();
    let _ = consume_nested(input);
    input.slice_from(start)
}

fn consume_nested(input: &mut Parser<'_>) -> Result<(), ParseError<()>> {
    CssParserShared::consume_nested(input)
}

#[cfg(test)]
#[path = "html_css_parser_tests.rs"]
mod tests;
