//! External graph-language surface for GraphFrame.
//!
//! This initial subset parses outgoing and undirected fixed-length MATCH patterns and a
//! property projection. It is not a complete GQL parser or an execution engine.
//! Link is Organon's name for the relationship in the external graph language.
//! Pattern payloads are shared with BaseFrame's internal `gql_ir` module.

mod pattern;
pub(crate) use pattern::parse_selection;

pub use pattern::{
    parse_match, Direction, GqlParseError, LinkPattern, MatchQuery, NodePattern, Property,
};
