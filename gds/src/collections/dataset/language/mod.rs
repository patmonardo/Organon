//! A Structure carries a judgment over documents that can ground a module or interpretation.

pub mod component;
pub mod concept;
pub mod judgment;
pub mod syllogism;
pub mod frames;

mod feature_parser;
pub use feature_parser::LanguageReading;
pub mod grammar;
pub mod module;
pub mod parse;
pub mod parser;
mod scaffolding;
pub mod stem;
pub mod stemmer;
pub mod structure;
mod structure_frames;
pub mod tag;
pub mod tagger;
pub mod text;
pub mod token;
pub mod tokenizer;
pub mod tree;

pub use component::*;
pub use frames::*;
pub use grammar::*;
pub use module::*;
pub use parse::*;
pub use parser::*;
pub use stem::*;
pub use stemmer::*;
pub use structure::*;
pub use tag::*;
pub use tagger::*;
pub use text::*;
pub use token::*;
pub use tokenizer::*;
pub use tree::*;
