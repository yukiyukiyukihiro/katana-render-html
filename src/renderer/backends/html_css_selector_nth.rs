use super::CssCompoundSelector;
use super::CssNthExpression;

pub(super) fn parse_nth_child<'a>(
    compound: &mut CssCompoundSelector,
    source: &'a str,
) -> Option<&'a str> {
    let rest = source.strip_prefix(":nth-child(")?;
    let end = rest.find(')')?;
    if compound.nth_child.is_some() {
        return None;
    }
    compound.nth_child = Some(CssNthExpression::parse(&rest[..end])?);
    Some(&rest[end + 1..])
}

impl CssNthExpression {
    pub(super) fn parse(source: &str) -> Option<Self> {
        let normalized = source
            .chars()
            .filter(|character| !character.is_ascii_whitespace())
            .collect::<String>()
            .to_ascii_lowercase();
        match normalized.as_str() {
            "odd" => return Some(Self { step: 2, offset: 1 }),
            "even" => return Some(Self { step: 2, offset: 0 }),
            _ => {}
        }
        let Some((step, offset)) = normalized.split_once('n') else {
            return Self::parse_integer(&normalized);
        };
        Some(Self {
            step: Self::parse_step(step)?,
            offset: Self::parse_offset(offset)?,
        })
    }

    fn parse_integer(source: &str) -> Option<Self> {
        match source.parse::<i32>() {
            Ok(offset) => Some(Self { step: 0, offset }),
            Err(error) => {
                tracing::debug!(?error, "invalid nth-child integer");
                None
            }
        }
    }

    fn parse_step(source: &str) -> Option<i32> {
        match source {
            "" | "+" => Some(1),
            "-" => Some(-1),
            value => match value.parse() {
                Ok(parsed) => Some(parsed),
                Err(error) => {
                    tracing::debug!(?error, "invalid nth-child step");
                    None
                }
            },
        }
    }

    fn parse_offset(source: &str) -> Option<i32> {
        if source.is_empty() {
            return Some(0);
        }
        match source.parse() {
            Ok(parsed) => Some(parsed),
            Err(error) => {
                tracing::debug!(?error, "invalid nth-child offset");
                None
            }
        }
    }
}
