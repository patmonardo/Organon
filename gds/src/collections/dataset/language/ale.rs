//! Reading ALE signatures: the type hierarchy and appropriateness of an ALE grammar.
//!
//! ALE (Carpenter and Penn) writes a signature as
//!
//! ```text
//! bot sub [list, atom].
//!   list sub [e_list, ne_list].
//!     ne_list sub [] intro [hd:bot, tl:list].
//! ```
//!
//! `T sub [S1, S2]` declares the immediate subtypes of `T`, and `T intro [f:v, ...]` the
//! features it introduces with their value restrictions, either in the same statement or
//! in its own. A grammar file has much else (constraints, lexical entries, rules), so this
//! reads only the statements that are `name sub ...` or `name intro ...` and skips the
//! rest, which makes the signature of any ALE grammar, such as the `hpsg.pl` that ships with
//! ALE, available as a [`Taxonomy`] and a [`Signature`].
//!
//! ALE assumes what a signature leaves unsaid: a type that is nobody's subtype is an
//! immediate subtype of `bot`, and a type that is only mentioned (in a restriction, say) is
//! a type with no subtypes. This reader does the same, so a grammar's own signature loads
//! as ALE reads it; everything else in this crate is stricter.
//!
//! Only the signature is read. Type constraints (`cons`) and their goals are Prolog and are
//! skipped.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::collections::dataset::language::signature::{Signature, SignatureError};
use crate::collections::dataset::language::taxonomy::{Taxonomy, TaxonomyError, BOT};

/// An ALE signature that cannot be read or built.
#[derive(Debug)]
pub enum AleError {
    /// A `sub` or `intro` statement that is not well formed.
    Syntax {
        line: usize,
        message: String,
    },
    /// A type declared with `sub` twice; ALE allows one declaration per type.
    DuplicateSub {
        sort: String,
        line: usize,
    },
    Taxonomy(TaxonomyError),
    Signature(SignatureError),
}

impl fmt::Display for AleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax { line, message } => write!(f, "ale signature, line {line}: {message}"),
            Self::DuplicateSub { sort, line } => write!(
                f,
                "ale signature, line {line}: `{sort}` already has a `sub` declaration"
            ),
            Self::Taxonomy(e) => write!(f, "ale signature: {e}"),
            Self::Signature(e) => write!(f, "ale signature: {e}"),
        }
    }
}

impl std::error::Error for AleError {}

impl From<TaxonomyError> for AleError {
    fn from(e: TaxonomyError) -> Self {
        Self::Taxonomy(e)
    }
}

impl From<SignatureError> for AleError {
    fn from(e: SignatureError) -> Self {
        Self::Signature(e)
    }
}

/// The `sub` and `intro` declarations of an ALE file, as read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AleSignature {
    /// `(subtype, supertype)`: each `T sub [S, ...]` gives `(S, T)`.
    pub edges: Vec<(String, String)>,
    /// `(type, feature, restriction)`.
    pub intro: Vec<(String, String, String)>,
    /// Every type the signature mentions, declared or not.
    pub types: BTreeSet<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    Name(String),
    Open,
    Close,
    Comma,
    Colon,
    Stop,
    Other,
}

fn tokens(text: &str) -> Vec<(usize, Token)> {
    let mut out = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.split('%').next().unwrap_or_default();
        let mut chars = line.chars().peekable();
        while let Some(c) = chars.next() {
            let token = match c {
                c if c.is_whitespace() => continue,
                '[' => Token::Open,
                ']' => Token::Close,
                ',' => Token::Comma,
                ':' => Token::Colon,
                '.' => Token::Stop,
                c if c.is_alphanumeric() || c == '_' => {
                    let mut name = c.to_string();
                    while let Some(&next) = chars.peek() {
                        if next.is_alphanumeric() || next == '_' {
                            name.push(next);
                            chars.next();
                        } else {
                            break;
                        }
                    }
                    Token::Name(name)
                }
                _ => Token::Other,
            };
            out.push((index + 1, token));
        }
    }
    out
}

impl AleSignature {
    /// Read the `sub` and `intro` statements of ALE source text; everything else is skipped.
    pub fn parse(text: &str) -> Result<Self, AleError> {
        let all = tokens(text);
        let mut signature = Self::default();
        let mut declared_sub: BTreeSet<String> = BTreeSet::new();
        let mut start = 0;
        while start < all.len() {
            // A statement runs to the next `.` that closes a bracket-free stretch.
            let mut end = start;
            let mut depth = 0_usize;
            while end < all.len() {
                match all[end].1 {
                    Token::Open => depth += 1,
                    Token::Close => depth = depth.saturating_sub(1),
                    Token::Stop if depth == 0 => break,
                    _ => {}
                }
                end += 1;
            }
            let statement = &all[start..end.min(all.len())];
            start = end + 1;
            let is_signature = matches!(
                (statement.first(), statement.get(1)),
                (Some((_, Token::Name(_))), Some((_, Token::Name(keyword))))
                    if keyword == "sub" || keyword == "intro"
            );
            if is_signature {
                signature.statement(statement, &mut declared_sub)?;
            }
        }
        // A type nobody is the subtype of is a subtype of bot (ALE), as is one only mentioned.
        let has_parent: BTreeSet<&String> =
            signature.edges.iter().map(|(child, _)| child).collect();
        let orphans: Vec<String> = signature
            .types
            .iter()
            .filter(|sort| *sort != BOT && !has_parent.contains(sort))
            .cloned()
            .collect();
        for orphan in orphans {
            signature.edges.push((orphan, BOT.to_string()));
        }
        Ok(signature)
    }

    fn statement(
        &mut self,
        statement: &[(usize, Token)],
        declared_sub: &mut BTreeSet<String>,
    ) -> Result<(), AleError> {
        let line = statement[0].0;
        let syntax = |message: &str| AleError::Syntax {
            line,
            message: message.to_string(),
        };
        let Token::Name(sort) = &statement[0].1 else {
            return Err(syntax("expected a type name"));
        };
        self.types.insert(sort.clone());
        let mut at = 1;
        while at < statement.len() {
            let Token::Name(keyword) = &statement[at].1 else {
                return Err(syntax("expected `sub` or `intro`"));
            };
            at += 1;
            if !matches!(statement.get(at), Some((_, Token::Open))) {
                return Err(syntax("expected `[` after the keyword"));
            }
            let close = statement[at..]
                .iter()
                .position(|(_, token)| *token == Token::Close)
                .map(|offset| at + offset)
                .ok_or_else(|| syntax("a list is not closed"))?;
            let items = &statement[at + 1..close];
            match keyword.as_str() {
                "sub" => {
                    if !declared_sub.insert(sort.clone()) {
                        return Err(AleError::DuplicateSub {
                            sort: sort.clone(),
                            line,
                        });
                    }
                    for item in items.split(|(_, token)| *token == Token::Comma) {
                        match item {
                            [] => {}
                            [(_, Token::Name(child))] => {
                                self.types.insert(child.clone());
                                self.edges.push((child.clone(), sort.clone()));
                            }
                            _ => return Err(syntax("a subtype list holds type names")),
                        }
                    }
                }
                "intro" => {
                    for item in items.split(|(_, token)| *token == Token::Comma) {
                        match item {
                            [] => {}
                            [(_, Token::Name(feature)), (_, Token::Colon), (_, Token::Name(value))] =>
                            {
                                self.types.insert(value.clone());
                                self.intro
                                    .push((sort.clone(), feature.clone(), value.clone()));
                            }
                            _ => return Err(syntax("`intro` holds feature:type pairs")),
                        }
                    }
                }
                other => return Err(syntax(&format!("unknown keyword `{other}`"))),
            }
            at = close + 1;
        }
        Ok(())
    }

    /// The type hierarchy, checked (rooted, bounded complete).
    pub fn taxonomy(&self) -> Result<Taxonomy, AleError> {
        Ok(Taxonomy::from_edges(self.edges.iter().cloned())?)
    }

    /// The hierarchy with its appropriateness, as ALE's compiler would build it.
    pub fn signature(&self) -> Result<Signature, AleError> {
        Ok(Signature::new(
            self.taxonomy()?,
            self.intro.iter().cloned(),
        )?)
    }

    /// How many subtypes each type declares: a hierarchy's shape at a glance.
    pub fn fan_out(&self) -> BTreeMap<&str, usize> {
        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
        for (_, parent) in &self.edges {
            *counts.entry(parent.as_str()).or_default() += 1;
        }
        counts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LISTS: &str = "
        bot sub [list, atom].        % the guide's lists
          list sub [e_list, ne_list].
            e_list sub [].
            ne_list sub []
                    intro [hd:bot,
                           tl:list].
          atom sub [a, b].
            a sub [].
            b sub [].
    ";

    #[test]
    fn the_guides_lists_are_read_and_built() {
        let read = AleSignature::parse(LISTS).expect("parsed");

        assert_eq!(read.types.len(), 7);
        assert!(read
            .edges
            .contains(&("ne_list".to_string(), "list".to_string())));
        assert_eq!(
            read.intro,
            [
                ("ne_list".to_string(), "hd".to_string(), "bot".to_string()),
                ("ne_list".to_string(), "tl".to_string(), "list".to_string()),
            ]
        );
        let signature = read.signature().expect("signature");
        assert_eq!(signature.approp("ne_list", "tl"), Some("list"));
        assert_eq!(signature.introducer("hd"), Some("ne_list"));
    }

    #[test]
    fn intro_may_come_in_its_own_statement_and_unsaid_types_are_assumed() {
        let read = AleSignature::parse(
            "
            person sub [adult].
            adult sub [].
            person intro [age:years].    % `years` is only mentioned
            ",
        )
        .expect("parsed");

        // ALE: a type nobody is a subtype of is below bot; a type only mentioned has no subtypes.
        let taxonomy = read.taxonomy().expect("taxonomy");
        assert!(taxonomy.subsumes("bot", "person").unwrap());
        assert!(taxonomy.subsumes("person", "adult").unwrap());
        assert!(taxonomy.subsumes("bot", "years").unwrap());
        assert_eq!(
            read.signature().unwrap().approp("adult", "age"),
            Some("years")
        );
    }

    #[test]
    fn everything_but_the_signature_is_skipped() {
        let read = AleSignature::parse(
            "
            :- discontiguous (lex_rule)/2.
            bot sub [t].
              t sub [].
            t cons f:a goal (go(X), ok).
            she ---> (t, a).
            rule x ===> y.
            ",
        )
        .expect("parsed");

        assert_eq!(read.edges, [("t".to_string(), "bot".to_string())]);
        assert!(read.intro.is_empty());
    }

    #[test]
    fn a_type_declared_twice_or_a_bad_list_is_refused_with_its_line() {
        assert!(matches!(
            AleSignature::parse("a sub [b].\nb sub [].\na sub [c]."),
            Err(AleError::DuplicateSub { sort, line }) if sort == "a" && line == 3
        ));
        assert!(matches!(
            AleSignature::parse("a sub [b c]."),
            Err(AleError::Syntax { line: 1, .. })
        ));
        assert!(matches!(
            AleSignature::parse("a intro [f]."),
            Err(AleError::Syntax { .. })
        ));
    }

    #[test]
    fn a_signature_that_is_not_bounded_complete_is_refused_as_ale_does() {
        // The guide's example: a and b both have c and d below them.
        let read =
            AleSignature::parse("bot sub [a,b]. a sub [c,d]. c sub []. d sub []. b sub [c,d].")
                .expect("parsed");

        assert!(matches!(
            read.taxonomy(),
            Err(AleError::Taxonomy(TaxonomyError::NotBoundedComplete { .. }))
        ));
        // The guide's repaired version loads.
        let repaired = AleSignature::parse(
            "bot sub [a,b]. a sub [e]. e sub [c,d]. c sub []. d sub []. b sub [e].",
        )
        .expect("parsed");
        assert!(repaired.taxonomy().is_ok());
    }

    /// ALE's own `hpsg.pl`, if the reference copy is here (`ref/` is not in the repository).
    fn hpsg() -> Option<String> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../ref/ale/files/grammars/hpsg.pl");
        std::fs::read_to_string(path).ok()
    }

    #[test]
    fn alexs_hpsg_signature_loads_and_derives_what_ale_says() {
        let Some(text) = hpsg() else {
            eprintln!("ref/ale is not here: skipping the HPSG signature");
            return;
        };
        let read = AleSignature::parse(&text).expect("parsed");
        let signature = read.signature().expect("ALE accepts it, so must we");

        // The lists: ne_list introduces hd and tl; its subsorts narrow them.
        assert_eq!(signature.introducer("hd"), Some("ne_list"));
        assert_eq!(signature.approp("ne_list", "hd"), Some("bot"));
        assert_eq!(signature.approp("ne_list_synsem", "hd"), Some("synsem"));
        assert_eq!(
            signature.approp("ne_list_synsem", "tl"),
            Some("list_synsem")
        );
        // e_list is below list_synsem, list_quant and list_sign; those unify to e_list.
        let taxonomy = signature.taxonomy();
        assert_eq!(
            taxonomy.unify("list_synsem", "list_quant").unwrap(),
            Some("e_list".to_string())
        );
        assert_eq!(
            taxonomy.unify("ne_list_synsem", "ne_list_sign").unwrap(),
            None
        );
        // Inherited features: a verb is a subst, which introduces prd and mod.
        let verb: Vec<&str> = signature.features("verb").iter().map(|(f, _)| *f).collect();
        assert_eq!(verb, ["aux", "inv", "mod", "prd", "vform"]);
        assert!(taxonomy.len() > 100);
    }
}
