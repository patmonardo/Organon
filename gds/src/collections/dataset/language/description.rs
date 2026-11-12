//! `Description`: the attribute-value logic Features are written in.
//!
//! Kasper and Rounds' descriptions as ALE has them (User's Guide, "Attribute-Value
//! Logic"), over a [`Signature`]:
//!
//! ```text
//! <desc> ::= <sort> | ?<variable> | <feature>:<desc> | <desc>,<desc> | <desc>;<desc>
//!          | [<feature>,...] == [<feature>,...] | ( <desc> )
//! ```
//!
//! A sort picks out the structures of that sort; `f:d` the structures whose `f` value
//! satisfies `d`; a comma is both, a semicolon is either; a variable stands for a node,
//! and the same variable twice for the *same* node (structure sharing); `[p]==[q]` says
//! two paths lead to one node. Variables are NLTK's `?x`, so sorts and features may be
//! written in any case. Precedence is the guide's: `==` binds tightest, then `:`, then
//! `,`, then `;`. (ALE's inequations, token non-identity, are left out.)
//!
//! What matters about a description is its **most general satisfier**, [`mgsat`]. Every
//! description without a disjunction has exactly one structure that satisfies it and
//! subsumes every other satisfier, with the sorts and the missing features inferred from
//! the Signature. That is what a Feature's Mark is: the least structure the Feature
//! says. A disjunction makes it a set ([`mgsats`]): ambiguity, up to `2^n` of them, which
//! is why the guide says to design the Taxonomy so that a Feature needs a sort, not a
//! disjunction (`animate`, not `masc ; fem`).
//!
//! From satisfiers come the logic: a description is [`satisfiable`] when it has one, and
//! [`entails`] another when every satisfier of the first is a satisfier of the second.
//!
//! [`mgsat`]: Description::mgsat
//! [`mgsats`]: Description::mgsats
//! [`satisfiable`]: Description::satisfiable
//! [`entails`]: Description::entails

use std::collections::BTreeMap;
use std::fmt;

use crate::collections::dataset::language::signature::Signature;
use crate::collections::dataset::language::structure::{Structure, StructureError, Workspace};
use crate::collections::dataset::language::taxonomy::BOT;

/// Disjunction multiplies: a description with more alternatives than this is refused.
pub const MAX_ALTERNATIVES: usize = 1024;

/// A description in the attribute-value logic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Description {
    /// All structures of this sort (or below).
    Sort(String),
    /// A node, named; the same name twice is the same node.
    Var(String),
    /// Structures whose value for the feature satisfies the description.
    Feature(String, Box<Description>),
    /// Both.
    And(Vec<Description>),
    /// Either.
    Or(Vec<Description>),
    /// The two paths, from here, lead to one node.
    Equal(Vec<String>, Vec<String>),
}

/// Why a description has no answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DescriptionError {
    /// The text is not a description.
    Parse { at: usize, message: String },
    /// The description names a sort or feature the Signature does not have.
    Structure(StructureError),
    /// No structure satisfies it; the reason is the first clash found.
    Unsatisfiable(StructureError),
    /// It has several most general satisfiers where one was asked for.
    Ambiguous { satisfiers: usize },
    /// Distributing the disjunctions makes more than [`MAX_ALTERNATIVES`] alternatives.
    TooManyAlternatives,
}

impl fmt::Display for DescriptionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse { at, message } => write!(f, "description: {message} (at {at})"),
            Self::Structure(e) => write!(f, "description: {e}"),
            Self::Unsatisfiable(e) => write!(f, "description is unsatisfiable: {e}"),
            Self::Ambiguous { satisfiers } => write!(
                f,
                "description has {satisfiers} most general satisfiers, not one"
            ),
            Self::TooManyAlternatives => write!(
                f,
                "description has more than {MAX_ALTERNATIVES} alternatives once disjunctions are \
                 distributed"
            ),
        }
    }
}

impl std::error::Error for DescriptionError {}

type Result<T> = std::result::Result<T, DescriptionError>;

impl Description {
    pub fn sort(sort: impl Into<String>) -> Self {
        Self::Sort(sort.into())
    }

    pub fn var(name: impl Into<String>) -> Self {
        Self::Var(name.into())
    }

    pub fn feature(feature: impl Into<String>, value: Description) -> Self {
        Self::Feature(feature.into(), Box::new(value))
    }

    pub fn and(parts: impl IntoIterator<Item = Description>) -> Self {
        Self::And(parts.into_iter().collect())
    }

    pub fn or(parts: impl IntoIterator<Item = Description>) -> Self {
        Self::Or(parts.into_iter().collect())
    }

    pub fn equal(left: &[&str], right: &[&str]) -> Self {
        Self::Equal(
            left.iter().map(|s| s.to_string()).collect(),
            right.iter().map(|s| s.to_string()).collect(),
        )
    }

    /// Read a description: `hd:a`, `(tl:list, ne_list)`, `hd:(a;b)`, `[hd]==[tl]`, `f:?x, g:?x`.
    pub fn parse(text: &str) -> Result<Self> {
        let mut parser = Parser::new(text)?;
        let description = parser.or()?;
        match parser.peek() {
            None => Ok(description),
            Some((at, _)) => Err(DescriptionError::Parse {
                at,
                message: "unexpected input after the description".to_string(),
            }),
        }
    }

    /// The most general satisfiers: the minimal structures that satisfy the description
    /// against the Signature, none subsuming another. Empty if it is unsatisfiable.
    /// A sort or feature the Signature lacks is an error, not an empty answer.
    pub fn mgsats(&self, signature: &Signature) -> Result<Vec<Structure>> {
        self.mgsats_from(signature, BOT)
    }

    /// As [`Description::mgsats`], for structures that are of `root` sort or below,
    /// instead of any sort. A Form's descriptions start at its record sort.
    pub fn mgsats_from(&self, signature: &Signature, root: &str) -> Result<Vec<Structure>> {
        self.satisfiers(signature, root).map(|(found, _)| found)
    }

    /// The most general satisfier: the one structure that satisfies a description with
    /// no disjunction and subsumes every other. [`DescriptionError::Unsatisfiable`] if
    /// there is none, [`DescriptionError::Ambiguous`] if there are several.
    pub fn mgsat(&self, signature: &Signature) -> Result<Structure> {
        self.mgsat_from(signature, BOT)
    }

    /// As [`Description::mgsat`], from the `root` sort.
    pub fn mgsat_from(&self, signature: &Signature, root: &str) -> Result<Structure> {
        let (mut found, first_clash) = self.satisfiers(signature, root)?;
        match found.len() {
            0 => Err(DescriptionError::Unsatisfiable(first_clash.unwrap_or(
                StructureError::SortClash {
                    left: String::new(),
                    right: String::new(),
                },
            ))),
            1 => Ok(found.remove(0)),
            satisfiers => Err(DescriptionError::Ambiguous { satisfiers }),
        }
    }

    /// Whether some structure satisfies the description.
    pub fn satisfiable(&self, signature: &Signature) -> Result<bool> {
        Ok(!self.mgsats(signature)?.is_empty())
    }

    /// Whether every structure that satisfies `self` satisfies `other`. Each most general
    /// satisfier of `self` must be below (subsumed by) some most general satisfier of
    /// `other`; an unsatisfiable description entails everything.
    pub fn entails(&self, other: &Description, signature: &Signature) -> Result<bool> {
        let ours = self.mgsats(signature)?;
        let theirs = other.mgsats(signature)?;
        let taxonomy = signature.taxonomy();
        Ok(ours
            .iter()
            .all(|mine| theirs.iter().any(|goal| goal.subsumes(mine, taxonomy))))
    }

    /// Whether `structure` satisfies the description: some most general satisfier
    /// subsumes it.
    pub fn satisfied_by(&self, structure: &Structure, signature: &Signature) -> Result<bool> {
        let taxonomy = signature.taxonomy();
        Ok(self
            .mgsats(signature)?
            .iter()
            .any(|satisfier| satisfier.subsumes(structure, taxonomy)))
    }

    /// Whether the two are satisfied by exactly the same structures.
    pub fn equivalent(&self, other: &Description, signature: &Signature) -> Result<bool> {
        Ok(self.entails(other, signature)? && other.entails(self, signature)?)
    }

    fn satisfiers(
        &self,
        signature: &Signature,
        root: &str,
    ) -> Result<(Vec<Structure>, Option<StructureError>)> {
        let mut found: Vec<Structure> = Vec::new();
        let mut first_clash = None;
        for alternative in self.alternatives()? {
            match satisfy_one(&alternative, signature, root) {
                Ok(structure) => {
                    if !found.contains(&structure) {
                        found.push(structure);
                    }
                }
                Err(e) if e.is_clash() => {
                    first_clash.get_or_insert(e);
                }
                Err(e) => return Err(DescriptionError::Structure(e)),
            }
        }
        // Keep only the most general: drop a satisfier another one subsumes.
        let taxonomy = signature.taxonomy();
        let kept: Vec<Structure> = found
            .iter()
            .enumerate()
            .filter(|(at, mine)| {
                !found.iter().enumerate().any(|(other_at, other)| {
                    other_at != *at
                        && other.subsumes(mine, taxonomy)
                        && (!mine.subsumes(other, taxonomy) || other_at < *at)
                })
            })
            .map(|(_, structure)| structure.clone())
            .collect();
        Ok((kept, first_clash))
    }

    /// Whether the description has a disjunction anywhere in it.
    pub fn has_disjunction(&self) -> bool {
        match self {
            Self::Sort(_) | Self::Var(_) | Self::Equal(..) => false,
            Self::Feature(_, value) => value.has_disjunction(),
            Self::And(parts) => parts.iter().any(Description::has_disjunction),
            Self::Or(_) => true,
        }
    }

    /// The description as disjunction-free alternatives: `f:(a;b)` becomes `f:a ; f:b`
    /// and a conjunction of disjunctions becomes the product.
    fn alternatives(&self) -> Result<Vec<Description>> {
        let alternatives = match self {
            Self::Sort(_) | Self::Var(_) | Self::Equal(..) => vec![self.clone()],
            Self::Feature(feature, value) => value
                .alternatives()?
                .into_iter()
                .map(|alternative| Self::feature(feature.clone(), alternative))
                .collect(),
            Self::And(parts) => {
                let mut product = vec![Vec::new()];
                for part in parts {
                    let options = part.alternatives()?;
                    if product.len().saturating_mul(options.len()) > MAX_ALTERNATIVES {
                        return Err(DescriptionError::TooManyAlternatives);
                    }
                    product = product
                        .iter()
                        .flat_map(|so_far| {
                            options.iter().map(move |option| {
                                let mut next = so_far.clone();
                                next.push(option.clone());
                                next
                            })
                        })
                        .collect();
                }
                product.into_iter().map(Self::And).collect()
            }
            Self::Or(parts) => {
                let mut all = Vec::new();
                for part in parts {
                    all.extend(part.alternatives()?);
                    if all.len() > MAX_ALTERNATIVES {
                        return Err(DescriptionError::TooManyAlternatives);
                    }
                }
                all
            }
        };
        Ok(alternatives)
    }
}

/// Make `node` satisfy a type constraint: a description with no disjunction, its variables
/// scoped to this one use. Called by the [`Workspace`] when a node's sort calls for it.
pub(super) fn satisfy_constraint(
    workspace: &mut Workspace<'_>,
    node: usize,
    constraint: &Description,
) -> std::result::Result<(), StructureError> {
    satisfy(workspace, node, constraint, &mut BTreeMap::new())
}

/// Build the most general satisfier of a description with no disjunction.
fn satisfy_one(
    description: &Description,
    signature: &Signature,
    root: &str,
) -> std::result::Result<Structure, StructureError> {
    let mut workspace = Workspace::new(signature);
    let root = workspace.node(root)?;
    let mut variables = BTreeMap::new();
    satisfy(&mut workspace, root, description, &mut variables)?;
    Ok(workspace.structure(root))
}

fn satisfy(
    workspace: &mut Workspace<'_>,
    node: usize,
    description: &Description,
    variables: &mut BTreeMap<String, usize>,
) -> std::result::Result<(), StructureError> {
    match description {
        Description::Sort(sort) => workspace.refine(node, sort),
        Description::Var(name) => match variables.get(name) {
            Some(&existing) => workspace.unify(node, existing),
            None => {
                variables.insert(name.clone(), node);
                Ok(())
            }
        },
        Description::Feature(feature, value) => {
            let at = workspace.feature(node, feature)?;
            satisfy(workspace, at, value, variables)
        }
        Description::And(parts) => {
            for part in parts {
                satisfy(workspace, node, part, variables)?;
            }
            Ok(())
        }
        Description::Equal(left, right) => {
            let a = follow(workspace, node, left)?;
            let b = follow(workspace, node, right)?;
            workspace.unify(a, b)
        }
        // Disjunctions were distributed before this.
        Description::Or(_) => unreachable!("alternatives are disjunction-free"),
    }
}

fn follow(
    workspace: &mut Workspace<'_>,
    node: usize,
    path: &[String],
) -> std::result::Result<usize, StructureError> {
    let mut at = node;
    for feature in path {
        at = workspace.feature(at, feature)?;
    }
    Ok(at)
}

// ---- reading and writing the text ---------------------------------------------------

impl fmt::Display for Description {
    /// ALE-style text; reading it back with [`Description::parse`] gives the same
    /// description up to how conjunctions and disjunctions are nested.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sort(sort) => write!(f, "{sort}"),
            Self::Var(name) => write!(f, "?{name}"),
            Self::Feature(feature, value) => match &**value {
                Self::And(_) | Self::Or(_) => write!(f, "{feature}:({value})"),
                _ => write!(f, "{feature}:{value}"),
            },
            Self::And(parts) => {
                for (at, part) in parts.iter().enumerate() {
                    if at > 0 {
                        write!(f, ", ")?;
                    }
                    match part {
                        Self::Or(_) | Self::And(_) => write!(f, "({part})")?,
                        _ => write!(f, "{part}")?,
                    }
                }
                Ok(())
            }
            Self::Or(parts) => {
                for (at, part) in parts.iter().enumerate() {
                    if at > 0 {
                        write!(f, " ; ")?;
                    }
                    match part {
                        Self::Or(_) => write!(f, "({part})")?,
                        _ => write!(f, "{part}")?,
                    }
                }
                Ok(())
            }
            Self::Equal(left, right) => write!(f, "[{}]==[{}]", left.join(","), right.join(",")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    Name(String),
    Var(String),
    Colon,
    Comma,
    Semicolon,
    Open,
    Close,
    OpenPath,
    ClosePath,
    Equals,
}

struct Parser {
    tokens: Vec<(usize, Token)>,
    at: usize,
}

impl Parser {
    fn new(text: &str) -> Result<Self> {
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        let mut tokens = Vec::new();
        let mut i = 0;
        let is_name = |c: char| c.is_alphanumeric() || matches!(c, '_' | '&' | '-' | '$' | '.');
        while i < chars.len() {
            let (position, c) = chars[i];
            match c {
                c if c.is_whitespace() => i += 1,
                ':' => {
                    tokens.push((position, Token::Colon));
                    i += 1;
                }
                ',' => {
                    tokens.push((position, Token::Comma));
                    i += 1;
                }
                ';' => {
                    tokens.push((position, Token::Semicolon));
                    i += 1;
                }
                '(' => {
                    tokens.push((position, Token::Open));
                    i += 1;
                }
                ')' => {
                    tokens.push((position, Token::Close));
                    i += 1;
                }
                '[' => {
                    tokens.push((position, Token::OpenPath));
                    i += 1;
                }
                ']' => {
                    tokens.push((position, Token::ClosePath));
                    i += 1;
                }
                '=' => {
                    if chars.get(i + 1).map(|(_, c)| *c) == Some('=') {
                        tokens.push((position, Token::Equals));
                        i += 2;
                    } else {
                        return Err(DescriptionError::Parse {
                            at: position,
                            message: "expected `==` (inequations are not supported)".to_string(),
                        });
                    }
                }
                '?' => {
                    let start = i + 1;
                    i = start;
                    while i < chars.len() && is_name(chars[i].1) {
                        i += 1;
                    }
                    if i == start {
                        return Err(DescriptionError::Parse {
                            at: position,
                            message: "a variable needs a name after `?`".to_string(),
                        });
                    }
                    let name: String = chars[start..i].iter().map(|(_, c)| *c).collect();
                    tokens.push((position, Token::Var(name)));
                }
                c if is_name(c) => {
                    let start = i;
                    while i < chars.len() && is_name(chars[i].1) {
                        i += 1;
                    }
                    let name: String = chars[start..i].iter().map(|(_, c)| *c).collect();
                    tokens.push((position, Token::Name(name)));
                }
                other => {
                    return Err(DescriptionError::Parse {
                        at: position,
                        message: format!("unexpected character `{other}`"),
                    })
                }
            }
        }
        Ok(Self { tokens, at: 0 })
    }

    fn peek(&self) -> Option<(usize, &Token)> {
        self.tokens.get(self.at).map(|(at, token)| (*at, token))
    }

    fn next(&mut self) -> Option<(usize, Token)> {
        let token = self.tokens.get(self.at).cloned();
        self.at += 1;
        token
    }

    fn end(&self) -> usize {
        self.tokens.last().map_or(0, |(at, _)| *at + 1)
    }

    fn expect(&mut self, wanted: Token, what: &str) -> Result<()> {
        match self.next() {
            Some((_, token)) if token == wanted => Ok(()),
            Some((at, _)) => Err(DescriptionError::Parse {
                at,
                message: format!("expected {what}"),
            }),
            None => Err(DescriptionError::Parse {
                at: self.end(),
                message: format!("expected {what}"),
            }),
        }
    }

    /// `;` binds loosest.
    fn or(&mut self) -> Result<Description> {
        let mut parts = vec![self.and()?];
        while matches!(self.peek(), Some((_, Token::Semicolon))) {
            self.next();
            parts.push(self.and()?);
        }
        Ok(if parts.len() == 1 {
            parts.remove(0)
        } else {
            Description::Or(parts)
        })
    }

    fn and(&mut self) -> Result<Description> {
        let mut parts = vec![self.item()?];
        while matches!(self.peek(), Some((_, Token::Comma))) {
            self.next();
            parts.push(self.item()?);
        }
        Ok(if parts.len() == 1 {
            parts.remove(0)
        } else {
            Description::And(parts)
        })
    }

    /// A name (a sort, or a feature if a colon follows), a variable, a parenthesized
    /// description, or a path equation. `f:g:d` is `f:(g:d)`.
    fn item(&mut self) -> Result<Description> {
        match self.next() {
            Some((_, Token::Name(name))) => {
                if matches!(self.peek(), Some((_, Token::Colon))) {
                    self.next();
                    Ok(Description::feature(name, self.item()?))
                } else {
                    Ok(Description::Sort(name))
                }
            }
            Some((_, Token::Var(name))) => Ok(Description::Var(name)),
            Some((_, Token::Open)) => {
                let inner = self.or()?;
                self.expect(Token::Close, "`)`")?;
                Ok(inner)
            }
            Some((_, Token::OpenPath)) => {
                let left = self.path()?;
                self.expect(Token::Equals, "`==` after a path")?;
                self.expect(Token::OpenPath, "`[` to start the second path")?;
                let right = self.path()?;
                Ok(Description::Equal(left, right))
            }
            Some((at, _)) => Err(DescriptionError::Parse {
                at,
                message: "expected a sort, a feature, a variable, `(` or `[`".to_string(),
            }),
            None => Err(DescriptionError::Parse {
                at: self.end(),
                message: "the description ends too soon".to_string(),
            }),
        }
    }

    /// The features of a path, after `[`, up to and including `]`.
    fn path(&mut self) -> Result<Vec<String>> {
        let mut path = Vec::new();
        if matches!(self.peek(), Some((_, Token::ClosePath))) {
            self.next();
            return Ok(path);
        }
        loop {
            match self.next() {
                Some((_, Token::Name(feature))) => path.push(feature),
                Some((at, _)) => {
                    return Err(DescriptionError::Parse {
                        at,
                        message: "expected a feature in the path".to_string(),
                    })
                }
                None => {
                    return Err(DescriptionError::Parse {
                        at: self.end(),
                        message: "the path ends too soon".to_string(),
                    })
                }
            }
            match self.next() {
                Some((_, Token::Comma)) => continue,
                Some((_, Token::ClosePath)) => return Ok(path),
                Some((at, _)) => {
                    return Err(DescriptionError::Parse {
                        at,
                        message: "expected `,` or `]` in the path".to_string(),
                    })
                }
                None => {
                    return Err(DescriptionError::Parse {
                        at: self.end(),
                        message: "the path ends too soon".to_string(),
                    })
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataset::language::taxonomy::Taxonomy;

    fn s(text: &str) -> String {
        text.to_string()
    }

    /// The guide's lists, with atoms `a` and `b` under `atom`.
    fn lists() -> Signature {
        Signature::new(
            Taxonomy::from_edges(
                [
                    ("list", "bot"),
                    ("atom", "bot"),
                    ("e_list", "list"),
                    ("ne_list", "list"),
                    ("a", "atom"),
                    ("b", "atom"),
                ]
                .map(|(x, y)| (s(x), s(y))),
            )
            .unwrap(),
            [("ne_list", "hd", "bot"), ("ne_list", "tl", "list")]
                .map(|(x, y, z)| (s(x), s(y), s(z))),
        )
        .unwrap()
    }

    fn mgsat(text: &str) -> Structure {
        Description::parse(text)
            .unwrap()
            .mgsat(&lists())
            .unwrap_or_else(|e| panic!("{text}: {e}"))
    }

    // ---- the guide's examples ----------------------------------------------------

    #[test]
    fn hd_a_is_satisfied_by_a_non_empty_list_with_a_list_tail() {
        // "ale must infer ne_list, and a TL value of type list" (User's Guide).
        let structure = mgsat("hd:a");

        assert_eq!(structure.to_string(), "ne_list\nHD a\nTL list");
        assert_eq!(structure.sort(), "ne_list");
        assert_eq!(structure.sort_at(&["hd"]), Some("a"));
        assert_eq!(structure.sort_at(&["tl"]), Some("list"));
        assert_eq!(structure.features_at(&[]), Some(vec!["hd", "tl"]));
    }

    #[test]
    fn a_disjunction_has_several_most_general_satisfiers() {
        let found = Description::parse("hd:(a;b)")
            .unwrap()
            .mgsats(&lists())
            .unwrap();

        assert_eq!(found.len(), 2);
        let heads: Vec<&str> = found.iter().map(|m| m.sort_at(&["hd"]).unwrap()).collect();
        assert_eq!(heads, ["a", "b"]);
    }

    #[test]
    fn a_vague_description_beats_an_ambiguous_one() {
        // hd:atom is one satisfier; hd:(a;b) is two; hd:atom entails hd:(a;b) but not conversely...
        let signature = lists();
        let vague = Description::parse("hd:atom").unwrap();
        let ambiguous = Description::parse("hd:(a;b)").unwrap();

        assert_eq!(vague.mgsats(&signature).unwrap().len(), 1);
        assert_eq!(ambiguous.mgsats(&signature).unwrap().len(), 2);
        // ... hd:a and hd:b each entail hd:atom, but the satisfier of hd:atom (HD atom)
        // satisfies neither a nor b: so the vague one does not entail the ambiguous.
        assert!(ambiguous.entails(&vague, &signature).unwrap());
        assert!(!vague.entails(&ambiguous, &signature).unwrap());
        assert!(!ambiguous.equivalent(&vague, &signature).unwrap());
    }

    #[test]
    fn logically_equivalent_descriptions_have_the_same_satisfier() {
        // "(tl:list, ne_list, hd:bot) and hd:bot are satisfied by exactly the same
        //  totally well-typed structures": the smaller is processed more efficiently.
        let signature = lists();
        let long = Description::parse("tl:list, ne_list, hd:bot").unwrap();
        let short = Description::parse("hd:bot").unwrap();

        assert!(long.equivalent(&short, &signature).unwrap());
        assert_eq!(
            long.mgsat(&signature).unwrap(),
            short.mgsat(&signature).unwrap()
        );
    }

    #[test]
    fn a_sort_alone_gets_its_appropriate_features_inferred() {
        let structure = mgsat("ne_list");

        assert_eq!(structure.sort_at(&["hd"]), Some("bot"));
        assert_eq!(structure.sort_at(&["tl"]), Some("list"));
        // a list in general carries nothing
        assert_eq!(mgsat("list").len(), 1);
        assert_eq!(mgsat("list").features_at(&[]), Some(vec![]));
    }

    #[test]
    fn a_path_equation_shares_a_node_and_a_variable_does_too() {
        // [hd]==[tl]: head and tail are one node, so the head is narrowed to a list.
        let by_path = mgsat("[hd]==[tl]");
        assert!(by_path.shares(&["hd"], &["tl"]));
        assert_eq!(by_path.sort_at(&["hd"]), Some("list"));

        // The same variable twice is the same thing.
        let by_variable = mgsat("hd:?x, tl:?x");
        assert_eq!(by_variable, by_path);
        // And it prints with a tag.
        assert_eq!(by_variable.to_string(), "ne_list\nHD [0] list\nTL [0]");

        // Sharing is more than equal information.
        let two_lists = mgsat("hd:list, tl:list");
        assert!(!two_lists.shares(&["hd"], &["tl"]));
        // (the guide: the structure without sharing is the more general one)
        assert!(two_lists.subsumes(&by_path, lists().taxonomy()));
        assert!(!by_path.subsumes(&two_lists, lists().taxonomy()));
    }

    #[test]
    fn sharing_can_be_a_cycle() {
        // A non-empty list that is its own tail: tl:?x with the whole list named ?x.
        let cyclic = mgsat("tl:?x, hd:atom, [tl]==[]");

        assert!(cyclic.shares(&[], &["tl"]));
        assert!(cyclic.shares(&[], &["tl", "tl", "tl"]));
        // A FeatStruct cannot hold a cycle at its root.
        assert!(cyclic.to_featstruct().is_none());
    }

    #[test]
    fn clashes_make_a_description_unsatisfiable_not_an_error() {
        let signature = lists();

        // e_list has no features; a and b are different atoms.
        for text in ["e_list, hd:a", "a, b", "ne_list, e_list", "hd:(a, b)"] {
            let description = Description::parse(text).unwrap();
            assert!(!description.satisfiable(&signature).unwrap(), "{text}");
            assert!(matches!(
                description.mgsat(&signature),
                Err(DescriptionError::Unsatisfiable(_))
            ));
            // An unsatisfiable description entails everything.
            assert!(description
                .entails(&Description::parse("hd:a").unwrap(), &signature)
                .unwrap());
        }
    }

    #[test]
    fn a_sort_or_feature_the_signature_lacks_is_an_error_not_a_clash() {
        let signature = lists();

        assert!(matches!(
            Description::parse("hd:nope").unwrap().mgsat(&signature),
            Err(DescriptionError::Structure(StructureError::UnknownSort(_)))
        ));
        assert!(matches!(
            Description::parse("nope:a").unwrap().mgsats(&signature),
            Err(DescriptionError::Structure(StructureError::UnknownFeature(
                _
            )))
        ));
    }

    #[test]
    fn ambiguity_is_reported_not_guessed() {
        assert!(matches!(
            Description::parse("hd:(a;b)").unwrap().mgsat(&lists()),
            Err(DescriptionError::Ambiguous { satisfiers: 2 })
        ));
    }

    #[test]
    fn a_disjunction_whose_alternatives_nest_keeps_only_the_most_general() {
        // hd:atom already covers hd:a, so `hd:atom ; hd:a` has one satisfier.
        let found = Description::parse("hd:atom ; hd:a")
            .unwrap()
            .mgsats(&lists())
            .unwrap();

        assert_eq!(found.len(), 1);
        assert_eq!(found[0].sort_at(&["hd"]), Some("atom"));
    }

    #[test]
    fn too_many_alternatives_are_refused() {
        // Eleven two-way disjunctions make 2^11 = 2048 alternatives.
        let text = (0..11).map(|_| "hd:(a;b)").collect::<Vec<_>>().join(", ");

        assert_eq!(
            Description::parse(&text).unwrap().mgsats(&lists()),
            Err(DescriptionError::TooManyAlternatives)
        );
    }

    // ---- type inference on the guide's relations ------------------------------------

    /// The guide's first-order terms: unary, binary and ternary propositions.
    fn relations() -> Signature {
        Signature::new(
            Taxonomy::from_edges(
                [
                    ("individual", "sem_obj"),
                    ("proposition", "sem_obj"),
                    ("a", "individual"),
                    ("b", "individual"),
                    ("atomic_prop", "proposition"),
                    ("relational_prop", "proposition"),
                    ("unary_prop", "relational_prop"),
                    ("transitive_prop", "relational_prop"),
                    ("binary_prop", "transitive_prop"),
                    ("ternary_prop", "transitive_prop"),
                ]
                .map(|(x, y)| (s(x), s(y))),
            )
            .unwrap(),
            [
                ("relational_prop", "arg1", "individual"),
                ("transitive_prop", "arg2", "individual"),
                ("ternary_prop", "arg3", "individual"),
            ]
            .map(|(x, y, z)| (s(x), s(y), s(z))),
        )
        .unwrap()
    }

    #[test]
    fn a_feature_infers_the_sort_it_is_introduced_at() {
        let signature = relations();
        let structure = Description::parse("arg2:a")
            .unwrap()
            .mgsat(&signature)
            .unwrap();

        // arg2 is introduced at transitive_prop, which also brings arg1.
        assert_eq!(structure.sort(), "transitive_prop");
        assert_eq!(structure.sort_at(&["arg1"]), Some("individual"));
        assert_eq!(structure.sort_at(&["arg2"]), Some("a"));
        assert_eq!(structure.features_at(&[]), Some(vec!["arg1", "arg2"]));
        assert!(structure.is_total(&signature));
    }

    #[test]
    fn order_does_not_change_the_answer_only_the_work() {
        // The guide: (arg1:a, binary_prop) is slower than (binary_prop, arg1:a), same meaning.
        let signature = relations();
        let slow = Description::parse("arg1:a, binary_prop").unwrap();
        let fast = Description::parse("binary_prop, arg1:a").unwrap();

        assert!(slow.equivalent(&fast, &signature).unwrap());
        assert_eq!(
            slow.mgsat(&signature).unwrap(),
            fast.mgsat(&signature).unwrap()
        );
        // and a unary proposition cannot have an arg2
        assert!(!Description::parse("unary_prop, arg2:a")
            .unwrap()
            .satisfiable(&signature)
            .unwrap());
    }

    #[test]
    fn every_satisfier_is_total_and_satisfies_its_own_description() {
        for signature in [lists(), relations()] {
            for text in [
                "bot",
                "hd:a",
                "ne_list",
                "[hd]==[tl]",
                "hd:?x, tl:hd:?x",
                "arg1:a, arg1:?x, ternary_prop",
                "arg3:b ; unary_prop",
                "transitive_prop, [arg1]==[arg2]",
                "relational_prop, arg1:individual",
            ] {
                let description = Description::parse(text).unwrap();
                let Ok(satisfiers) = description.mgsats(&signature) else {
                    // The text names sorts of the other signature.
                    continue;
                };
                for structure in &satisfiers {
                    assert!(structure.is_total(&signature), "{text}: {structure}");
                    assert!(
                        description.satisfied_by(structure, &signature).unwrap(),
                        "{text}: {structure}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_node_reached_by_two_paths_is_narrowed_by_both() {
        // arg1 and arg2 are one node; arg1 is individual, arg2 is a: so it is a.
        let signature = relations();
        let structure = Description::parse("[arg1]==[arg2], arg2:a")
            .unwrap()
            .mgsat(&signature)
            .unwrap();

        assert!(structure.shares(&["arg1"], &["arg2"]));
        assert_eq!(structure.sort_at(&["arg1"]), Some("a"));
    }

    // ---- the text ------------------------------------------------------------------

    #[test]
    fn precedence_is_the_guides() {
        // a, b ; c, d ; e  =  (a,b);(c,d);e
        let loose = Description::parse("a, b ; c, d ; e").unwrap();
        let tight = Description::parse("(a,b);(c,d);e").unwrap();
        assert_eq!(loose, tight);

        // f:g:bot,h:j  =  (f:(g:bot)),(h:j)
        assert_eq!(
            Description::parse("f:g:bot,h:j").unwrap(),
            Description::parse("(f:(g:bot)),(h:j)").unwrap()
        );
        // f:[g]==[h],h:j  =  (f:([g]==[h])),(h:j)
        assert_eq!(
            Description::parse("f:[g]==[h],h:j").unwrap(),
            Description::parse("(f:([g]==[h])),(h:j)").unwrap()
        );
    }

    #[test]
    fn a_description_prints_as_text_that_reads_back() {
        for text in [
            "hd:a",
            "tl:list, ne_list, hd:bot",
            "hd:(a ; b)",
            "[hd]==[tl]",
            "hd:?x, tl:?x",
            "(a, b) ; c",
            "f:g:h",
            "[]==[tl,tl]",
        ] {
            let parsed = Description::parse(text).unwrap();
            assert_eq!(
                Description::parse(&parsed.to_string()).unwrap(),
                parsed,
                "{text} printed as {parsed}"
            );
        }
    }

    #[test]
    fn bad_text_is_a_parse_error_with_a_position() {
        for (text, fragment) in [
            ("hd:", "ends too soon"),
            ("(hd:a", "`)`"),
            ("hd:a)", "unexpected input"),
            ("[hd]=[tl]", "`==`"),
            ("hd =\\= tl", "inequations"),
            ("hd:#", "unexpected character"),
            ("?", "variable"),
        ] {
            match Description::parse(text) {
                Err(DescriptionError::Parse { message, .. }) => {
                    assert!(message.contains(fragment), "{text}: {message}")
                }
                other => panic!("{text}: expected a parse error, got {other:?}"),
            }
        }
    }

    // ---- the Mark -------------------------------------------------------------------

    #[test]
    fn the_mark_of_a_feature_is_its_satisfier_as_an_nltk_feature_structure() {
        use crate::collections::dataset::feature::featstruct::{FeatStruct, FeatValue};

        let mark = mgsat("hd:a")
            .to_featstruct()
            .expect("not cyclic at the root");

        let FeatStruct::Dict(dict) = &mark else {
            panic!("a dict")
        };
        assert_eq!(dict.get("*sort*"), Some(&FeatValue::text("ne_list")));
        // a leaf is NLTK's atom: the value is the sort's name
        assert_eq!(dict.get("hd"), Some(&FeatValue::text("a")));
        assert_eq!(dict.get("tl"), Some(&FeatValue::text("list")));
    }

    // ---- type constraints (`cons`) ----------------------------------------------------

    fn constrained(
        edges: &[(&str, &str)],
        intro: &[(&str, &str, &str)],
        cons: &[(&str, &str)],
    ) -> std::result::Result<
        Signature,
        crate::collections::dataset::language::signature::SignatureError,
    > {
        Signature::new(
            Taxonomy::from_edges(edges.iter().map(|(a, b)| (s(a), s(b)))).unwrap(),
            intro.iter().map(|(a, b, c)| (s(a), s(b), s(c))),
        )
        .unwrap()
        .with_constraints(
            cons.iter()
                .map(|(sort, text)| (s(sort), Description::parse(text).unwrap())),
        )
    }

    /// `sign intro [subj:agr, obj:agr]`, and a `reflexive` sign whose subject and object
    /// are one: `reflexive cons [subj]==[obj]`.
    fn signs() -> Signature {
        constrained(
            &[
                ("sign", "bot"),
                ("agr", "bot"),
                ("reflexive", "sign"),
                ("refl_subj", "reflexive"),
                ("sg", "bot"),
                ("pl", "bot"),
            ],
            &[
                ("sign", "subj", "agr"),
                ("sign", "obj", "agr"),
                ("agr", "num", "bot"),
            ],
            &[("reflexive", "[subj]==[obj]")],
        )
        .expect("signature")
    }

    #[test]
    fn a_constraint_is_enforced_when_a_node_has_the_sort() {
        let signs = signs();
        let satisfier = |text: &str| Description::parse(text).unwrap().mgsat(&signs);

        // The sort alone brings the sharing.
        let reflexive = satisfier("reflexive").unwrap();
        assert!(reflexive.shares(&["subj"], &["obj"]));
        // The sharing carries information both ways.
        let carried = satisfier("reflexive, subj:num:sg").unwrap();
        assert_eq!(carried.sort_at(&["obj", "num"]), Some("sg"));
        // Without the sort there is no sharing, and the two may differ.
        let apart = satisfier("sign, subj:num:sg, obj:num:pl").unwrap();
        assert!(!apart.shares(&["subj"], &["obj"]));
        // A sort that is below reflexive inherits the constraint.
        assert!(satisfier("refl_subj").unwrap().shares(&["subj"], &["obj"]));
        assert_eq!(signs.constrained_at_or_above("refl_subj"), ["reflexive"]);
        assert!(signs.constrained_at_or_above("sign").is_empty());
    }

    #[test]
    fn a_constraint_fires_whichever_way_the_node_comes_to_the_sort() {
        let signs = signs();
        let description = |text: &str| Description::parse(text).unwrap();

        // Different numbers, then the sort: the constraint then needs them to be one.
        assert!(!description("sign, subj:num:sg, obj:num:pl, reflexive")
            .satisfiable(&signs)
            .unwrap());
        assert!(!description("reflexive, subj:num:sg, obj:num:pl")
            .satisfiable(&signs)
            .unwrap());
        // Reaching the sort by narrowing a feature's value is the same.
        let by_unification = description("subj:?x, obj:?x, reflexive");
        assert!(by_unification.satisfiable(&signs).unwrap());
    }

    #[test]
    fn a_constraint_makes_entailments_a_description_does_not_state() {
        let signs = signs();
        let reflexive = Description::parse("reflexive").unwrap();
        let shared = Description::parse("[subj]==[obj]").unwrap();

        assert!(reflexive.entails(&shared, &signs).unwrap());
        // ... and not the other way: sharing does not make a sign reflexive.
        assert!(!shared.entails(&reflexive, &signs).unwrap());
    }

    /// `person intro [age:stage]`; an `adult` person is `grown`.
    fn people() -> Signature {
        constrained(
            &[
                ("person", "bot"),
                ("stage", "bot"),
                ("child", "stage"),
                ("grown", "stage"),
                ("adult", "person"),
                ("family", "bot"),
                ("adult_family", "family"),
            ],
            &[("person", "age", "stage"), ("family", "head", "person")],
            &[("adult", "age:grown"), ("adult_family", "head:adult")],
        )
        .expect("signature")
    }

    #[test]
    fn a_constraint_can_fix_a_value_and_cascade() {
        let people = people();
        let satisfier = |text: &str| Description::parse(text).unwrap().mgsat(&people);

        assert_eq!(satisfier("adult").unwrap().sort_at(&["age"]), Some("grown"));
        // A person is not an adult because of their age: the constraint goes one way.
        assert_eq!(satisfier("person, age:grown").unwrap().sort(), "person");
        // A constraint's own constraint: the head of an adult family is an adult,
        // whose age is grown.
        let family = satisfier("adult_family").unwrap();
        assert_eq!(family.sort_at(&["head"]), Some("adult"));
        assert_eq!(family.sort_at(&["head", "age"]), Some("grown"));
        assert!(family.is_total(&people));
        // And a clash with a constraint is unsatisfiability, not an error.
        let child_adult = Description::parse("adult, age:child").unwrap();
        assert!(!child_adult.satisfiable(&people).unwrap());
        assert!(!Description::parse("adult_family, head:age:child")
            .unwrap()
            .satisfiable(&people)
            .unwrap());
    }

    #[test]
    fn a_bad_constraint_is_refused_when_it_is_declared() {
        use crate::collections::dataset::language::signature::SignatureError;
        let edges = [("a", "bot"), ("b", "bot"), ("c", "bot")];
        let intro = [("a", "f", "bot"), ("b", "g", "bot")];

        assert!(matches!(
            constrained(&edges, &intro, &[("bot", "a")]),
            Err(SignatureError::ConstraintOnBot)
        ));
        assert!(matches!(
            constrained(&edges, &intro, &[("a", "f:b ; f:c")]),
            Err(SignatureError::DisjunctiveConstraint { sort }) if sort == "a"
        ));
        assert!(matches!(
            constrained(&edges, &intro, &[("nope", "f:b")]),
            Err(SignatureError::UnknownSort { sort }) if sort == "nope"
        ));
        // A sort or feature that is not there is a hard error at the sort it is declared on.
        assert!(matches!(
            constrained(&edges, &intro, &[("a", "f:nope")]),
            Err(SignatureError::Constraint { sort, error: StructureError::UnknownSort(_) })
                if sort == "a"
        ));
        assert!(matches!(
            constrained(&edges, &intro, &[("a", "zzz:b")]),
            Err(SignatureError::Constraint {
                error: StructureError::UnknownFeature(_),
                ..
            })
        ));
    }

    #[test]
    fn a_sort_nothing_can_satisfy_is_refused() {
        use crate::collections::dataset::language::signature::SignatureError;
        // A person's age is grown; an adult's is child: no adult exists.
        let error = constrained(
            &[
                ("person", "bot"),
                ("stage", "bot"),
                ("child", "stage"),
                ("grown", "stage"),
                ("adult", "person"),
            ],
            &[("person", "age", "stage")],
            &[("person", "age:grown"), ("adult", "age:child")],
        )
        .expect_err("adult is impossible");

        assert!(matches!(
            error,
            SignatureError::UnsatisfiableConstraint { sort, .. } if sort == "adult"
        ));
    }

    #[test]
    fn constraints_that_make_structures_without_end_are_refused_not_hung() {
        use crate::collections::dataset::language::signature::SignatureError;
        // a needs an f that is a b; b needs a g that is an a: a, b, a, b, ...
        let error = constrained(
            &[("a", "bot"), ("b", "bot")],
            &[("a", "f", "bot"), ("b", "g", "bot")],
            &[("a", "f:b"), ("b", "g:a")],
        )
        .expect_err("no finite structure");

        assert!(
            matches!(error, SignatureError::ConstraintsDiverge { .. }),
            "{error}"
        );
        // A recursion that stops is fine: only a non-empty list has a tail, and the tail
        // of a constrained list is a list.
        assert!(constrained(
            &[("list", "bot"), ("e_list", "list"), ("ne_list", "list")],
            &[("ne_list", "tl", "list")],
            &[("ne_list", "tl:list")],
        )
        .is_ok());
    }

    #[test]
    fn constraints_are_part_of_what_a_signature_pins() {
        let tax =
            Taxonomy::from_edges([(s("a"), s("bot")), (s("b"), s("bot")), (s("c"), s("bot"))])
                .unwrap();
        let bare = Signature::new(tax, [(s("a"), s("f"), s("bot"))]).unwrap();
        let with = |text: &str| {
            bare.clone()
                .with_constraints([(s("a"), Description::parse(text).unwrap())])
                .unwrap()
        };

        // None leaves the hash as it was; different constraints are different hashes.
        assert_eq!(
            bare.fingerprint().unwrap(),
            bare.clone()
                .with_constraints([])
                .unwrap()
                .fingerprint()
                .unwrap()
        );
        assert_ne!(
            bare.fingerprint().unwrap(),
            with("f:b").fingerprint().unwrap()
        );
        assert_ne!(
            with("f:b").fingerprint().unwrap(),
            with("f:c").fingerprint().unwrap()
        );
        assert_eq!(bare.constraint("a"), None);
        assert_eq!(
            with("f:b").constraint("a"),
            Some(&Description::parse("f:b").unwrap())
        );
        // `a cons f:a` is not a constraint, it is an endless line of a's.
        assert!(bare
            .clone()
            .with_constraints([(s("a"), Description::parse("f:a").unwrap())])
            .is_err());
    }
}
