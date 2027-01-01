//! A small, explicit graph-pattern representation and parser.

pub use crate::collections::dataset::base_frame::gql_ir::{
    Direction, LinkPattern, MatchQuery, NodePattern, Property,
};

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("graph query at byte {offset}: {message}")]
pub struct GqlParseError {
    pub offset: usize,
    pub message: String,
}

struct Parser<'a> {
    input: &'a str,
    offset: usize,
}

impl<'a> Parser<'a> {
    fn rest(&self) -> &'a str {
        &self.input[self.offset..]
    }
    fn whitespace(&mut self) {
        while let Some(c) = self.rest().chars().next() {
            if !c.is_whitespace() {
                break;
            }
            self.offset += c.len_utf8();
        }
    }
    fn error(&self, message: impl Into<String>) -> GqlParseError {
        GqlParseError {
            offset: self.offset,
            message: message.into(),
        }
    }
    fn take(&mut self, token: &str) -> bool {
        self.whitespace();
        if self.rest().starts_with(token) {
            self.offset += token.len();
            true
        } else {
            false
        }
    }
    fn expect(&mut self, token: &str) -> Result<(), GqlParseError> {
        if self.take(token) {
            Ok(())
        } else {
            Err(self.error(format!("expected `{token}`")))
        }
    }
    fn ident(&mut self) -> Result<String, GqlParseError> {
        self.whitespace();
        let mut len = 0;
        for (index, c) in self.rest().char_indices() {
            if if index == 0 {
                c.is_ascii_alphabetic() || c == '_'
            } else {
                c.is_ascii_alphanumeric() || c == '_'
            } {
                len = index + c.len_utf8();
            } else {
                break;
            }
        }
        if len == 0 {
            return Err(self.error("expected identifier"));
        }
        let value = self.rest()[..len].to_owned();
        self.offset += len;
        Ok(value)
    }
    fn keyword(&mut self, expected: &str) -> Result<(), GqlParseError> {
        let offset = {
            self.whitespace();
            self.offset
        };
        if self.ident()?.eq_ignore_ascii_case(expected) {
            Ok(())
        } else {
            Err(GqlParseError {
                offset,
                message: format!("expected `{expected}`"),
            })
        }
    }
    fn node(&mut self) -> Result<NodePattern, GqlParseError> {
        self.expect("(")?;
        let variable = self.ident()?;
        let label = if self.take(":") {
            Some(self.ident()?)
        } else {
            None
        };
        self.expect(")")?;
        Ok(NodePattern::new(variable, label))
    }
}

fn path(p: &mut Parser<'_>) -> Result<(NodePattern, Vec<LinkPattern>), GqlParseError> {
    p.keyword("MATCH")?;
    let start = p.node()?;
    let mut links = Vec::new();
    while p.take("-") {
        let (variable, label) = if p.take("[") {
            let variable = if p.take(":") { None } else { Some(p.ident()?) };
            let label = if variable.is_none() {
                Some(p.ident()?)
            } else if p.take(":") {
                Some(p.ident()?)
            } else {
                None
            };
            p.expect("]")?;
            (variable, label)
        } else {
            (None, None)
        };
        let direction = if p.take("->") {
            Some(Direction::Outgoing)
        } else {
            p.expect("-")?;
            None
        };
        let target = p.node()?;
        links.push(LinkPattern {
            variable,
            label,
            direction,
            target,
        });
    }
    Ok((start, links))
}

pub(crate) struct Selection {
    pub start: NodePattern,
    pub links: Vec<LinkPattern>,
    pub predicate: Option<(Property, bool, String)>,
    pub fields: Vec<Property>,
}

/// Bounded MATCH for a stage graph. Keep the original topology grammar
/// independent. Only a quoted string literal can appear on the right.
pub(crate) fn parse_selection(input: &str) -> Result<Selection, GqlParseError> {
    let mut p = Parser { input, offset: 0 };
    let (start, links) = path(&mut p)?;
    let property = |p: &mut Parser<'_>| -> Result<_, GqlParseError> {
        let variable = p.ident()?;
        p.expect(".")?;
        Ok(Property::new(variable, p.ident()?))
    };
    let next = p.ident()?;
    let predicate = if next.eq_ignore_ascii_case("WHERE") {
        let field = property(&mut p)?;
        let equal = if p.take("<>") {
            false
        } else {
            p.expect("=")?;
            true
        };
        p.expect("'")?;
        let mut value = String::new();
        loop {
            let len = p
                .rest()
                .find('\'')
                .ok_or_else(|| p.error("unterminated string"))?;
            value.push_str(&p.rest()[..len]);
            p.offset += len + 1;
            if !p.rest().starts_with('\'') {
                break;
            }
            p.offset += 1;
            value.push('\'');
        }
        p.keyword("RETURN")?;
        Some((field, equal, value))
    } else if next.eq_ignore_ascii_case("RETURN") {
        None
    } else {
        return Err(p.error("expected WHERE or RETURN"));
    };
    let mut fields = vec![property(&mut p)?];
    while p.take(",") {
        fields.push(property(&mut p)?);
    }
    p.take(";");
    p.whitespace();
    if !p.rest().is_empty() {
        return Err(p.error("unsupported trailing input"));
    }
    Ok(Selection {
        start,
        links,
        predicate,
        fields,
    })
}

/// Parse `MATCH (a:A)-[:TYPE]->(b)-->(c) RETURN c.name`.
/// Unsupported forms and trailing input are rejected; execution is separate.
pub fn parse_match(input: &str) -> Result<MatchQuery, GqlParseError> {
    let mut p = Parser { input, offset: 0 };
    let (start, links) = path(&mut p)?;
    if links.is_empty() {
        return Err(p.error("expected a Link pattern"));
    }
    p.keyword("RETURN")?;
    let variable = p.ident()?;
    p.expect(".")?;
    let name = p.ident()?;
    p.take(";");
    p.whitespace();
    if !p.rest().is_empty() {
        return Err(p.error("unsupported trailing input"));
    }
    if variable != start.variable
        && !links.iter().any(|link| {
            link.target.variable == variable || link.variable.as_deref() == Some(&variable)
        })
    {
        return Err(p.error(format!("unbound variable `{variable}`")));
    }
    Ok(MatchQuery {
        start,
        links,
        projection: Property { variable, name },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_first_triadic_selection_pattern() {
        let query = parse_match("MATCH (a:A)-[:KNOWS]->(b)-->(c) RETURN c.name").unwrap();
        assert_eq!(
            query.start,
            NodePattern {
                variable: "a".into(),
                label: Some("A".into()),
                properties: Default::default(),
                identity: None
            }
        );
        assert_eq!(query.links.len(), 2);
        assert_eq!(query.links[0].label.as_deref(), Some("KNOWS"));
        assert_eq!(query.links[1].target.variable, "c");
        assert_eq!(
            query.projection,
            Property {
                variable: "c".into(),
                name: "name".into()
            }
        );
        let tree = crate::collections::dataset::base_frame::gql_ir::AstNode::from(query);
        match tree {
            crate::collections::dataset::base_frame::gql_ir::AstNode::Project {
                input,
                property,
            } => {
                assert_eq!(property.variable, "c");
                assert!(
                    matches!(*input, crate::collections::dataset::base_frame::gql_ir::AstNode::Match { links, .. } if links.len() == 2)
                );
            }
            _ => panic!("expected projection over match"),
        }
    }

    #[test]
    fn undirected_path_parses_named_and_anonymous_hops() {
        let query = parse_match("MATCH (a)-[r:R]-(b)--(c)-->(d) RETURN r.id").unwrap();
        assert_eq!(query.links[0].direction, None);
        assert_eq!(query.links[1].direction, None);
        assert_eq!(query.links[2].direction, Some(Direction::Outgoing));
        assert!(parse_match("MATCH (a)-[r:R](b) RETURN r.id").is_err());
    }

    #[test]
    fn refuses_unsupported_or_unbound_queries() {
        assert!(parse_match("MATCH (a)-->(b) RETURN missing.name").is_err());
        assert!(parse_match("MATCH (a)-->(b) RETURN b.name LIMIT 1").is_err());
        assert!(parse_match("MATCH (a)<--(b) RETURN b.name").is_err());
    }
}
