use std::{fmt, str::FromStr};

use super::{Predicate, RepositoryQuery, Selection};

#[derive(Debug, PartialEq, Eq)]
pub struct QueryParseError {
    pub offset: usize,
    pub expected: &'static str,
}

impl fmt::Display for QueryParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "expected {} at byte {}", self.expected, self.offset)
    }
}

impl std::error::Error for QueryParseError {}

impl FromStr for RepositoryQuery {
    type Err = QueryParseError;

    fn from_str(source: &str) -> Result<Self, Self::Err> {
        let mut parser = Parser {
            source,
            rest: source.trim_start(),
        };
        let query = parser.query(1)?;
        if !parser.rest.is_empty() {
            return Err(parser.error("end of package query"));
        }
        Ok(query)
    }
}

#[derive(Clone, Copy)]
struct Parser<'a> {
    source: &'a str,
    rest: &'a str,
}

impl Parser<'_> {
    fn query(&mut self, min_precedence: u8) -> Result<RepositoryQuery, QueryParseError> {
        use RepositoryQuery::*;
        let mut left = self.postfix()?;
        while self
            .rest
            .starts_with(|c: char| c.is_ascii_alphabetic() || matches!(c, '(' | '~'))
        {
            left = Compose(Box::new(left), Box::new(self.postfix()?));
        }
        while let Some(operator) = self.rest.chars().next() {
            let (precedence, combine): (
                _,
                fn(Box<RepositoryQuery>, Box<RepositoryQuery>) -> RepositoryQuery,
            ) = match operator {
                '&' => (2, Intersect),
                '-' => (1, Difference),
                '|' => (1, Union),
                _ => break,
            };
            if precedence < min_precedence {
                break;
            }
            self.advance(1);
            left = combine(Box::new(left), Box::new(self.query(precedence + 1)?));
        }
        Ok(left)
    }

    fn postfix(&mut self) -> Result<RepositoryQuery, QueryParseError> {
        use RepositoryQuery::*;
        let mut query = self.atom()?;
        while let Some(operator) = self.rest.chars().next() {
            let wrap = match operator {
                '*' => ReflexiveTransitive,
                '+' => Transitive,
                '?' => Optional,
                _ => break,
            };
            self.advance(1);
            query = wrap(Box::new(query));
        }
        Ok(query)
    }

    fn atom(&mut self) -> Result<RepositoryQuery, QueryParseError> {
        use RepositoryQuery::*;
        const KEYWORDS: [(&str, RepositoryQuery); 13] = [
            ("Identity", Identity),
            ("Requires", Requires),
            ("RequiredBy", RequiredBy),
            ("Includes", Includes),
            ("IncludedBy", IncludedBy),
            ("Subtheories", Subtheories),
            ("SubtheoryOf", SubtheoryOf),
            ("Versions", Versions),
            ("Latest", Latest),
            ("Deprecated", Deprecated),
            ("Obsolete", Obsolete),
            ("All", Constant(Selection::All)),
            ("None", Constant(Selection::None)),
        ];
        for (keyword, query) in KEYWORDS {
            if self.consume(keyword) {
                return Ok(query);
            }
        }
        if self.rest.starts_with(|c: char| c.is_ascii_lowercase()) {
            return self.selection().map(Constant);
        }
        let mut candidate = *self;
        if let Ok(predicate) = candidate.predicate(1) {
            *self = candidate;
            return Ok(Filter(predicate));
        }
        if self.consume("(") {
            let query = self.query(1)?;
            self.expect_close()?;
            return Ok(query);
        }
        Err(self.error("a local package query"))
    }

    fn predicate(&mut self, min_precedence: u8) -> Result<Predicate, QueryParseError> {
        let mut left = self.predicate_atom()?;
        loop {
            let (symbol, precedence, combine): (
                _,
                _,
                fn(Box<Predicate>, Box<Predicate>) -> Predicate,
            ) = if self.rest.starts_with("/\\") {
                ("/\\", 2, Predicate::And)
            } else if self.rest.starts_with("\\/") {
                ("\\/", 1, Predicate::Or)
            } else {
                break;
            };
            if precedence < min_precedence {
                break;
            }
            self.advance(symbol.len());
            left = combine(Box::new(left), Box::new(self.predicate(precedence + 1)?));
        }
        Ok(left)
    }

    fn predicate_atom(&mut self) -> Result<Predicate, QueryParseError> {
        if self.consume("~") {
            return Ok(Predicate::Not(Box::new(self.predicate_atom()?)));
        }
        if self.consume("(") {
            let predicate = self.predicate(1)?;
            self.expect_close()?;
            return Ok(predicate);
        }
        for (keyword, predicate) in [
            ("Empty", Predicate::Empty),
            ("Closed", Predicate::Closed),
            ("Acyclic", Predicate::Acyclic),
        ] {
            if self.consume(keyword) {
                return Ok(predicate);
            }
        }
        Err(self.error("a local package predicate"))
    }

    fn selection(&mut self) -> Result<Selection, QueryParseError> {
        let original = self.rest;
        let mut tail = original;
        loop {
            tail = tail.trim_start_matches(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit());
            let Some(after_hyphen) = tail.strip_prefix('-') else {
                break;
            };
            if after_hyphen.starts_with(|c: char| c.is_ascii_lowercase()) {
                tail = after_hyphen;
                continue;
            }
            if after_hyphen.starts_with(|c: char| c.is_ascii_digit()) {
                tail = after_hyphen.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
                let len = original.len() - tail.len();
                let release = original[..len]
                    .parse()
                    .map_err(|_| self.error("a package release"))?;
                self.advance(len);
                return Ok(Selection::Release(release));
            }
            break;
        }
        let len = original.len() - tail.len();
        self.advance(len);
        Ok(Selection::Name(original[..len].to_owned()))
    }

    fn advance(&mut self, bytes: usize) {
        self.rest = self.rest[bytes..].trim_start();
    }

    fn consume(&mut self, token: &str) -> bool {
        if self.rest.starts_with(token) {
            self.advance(token.len());
            true
        } else {
            false
        }
    }

    fn expect_close(&mut self) -> Result<(), QueryParseError> {
        if self.consume(")") {
            Ok(())
        } else {
            Err(self.error("')'"))
        }
    }

    fn error(&self, expected: &'static str) -> QueryParseError {
        QueryParseError {
            offset: self.source.len() - self.rest.len(),
            expected,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Predicate, RepositoryQuery::*, Selection};

    #[test]
    fn binds_postfix_then_composition_then_intersection_before_difference() {
        let release = Constant(Selection::Release("example-2.10".parse().unwrap()));
        let expected = Difference(
            Box::new(Constant(Selection::All)),
            Box::new(Intersect(
                Box::new(Compose(
                    Box::new(Transitive(Box::new(Includes))),
                    Box::new(release),
                )),
                Box::new(Filter(Predicate::Not(Box::new(Predicate::Empty)))),
            )),
        );
        assert_eq!(
            "All - Includes+ example-2.10 & ~Empty".parse(),
            Ok(expected)
        );
    }
}
