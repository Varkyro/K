//! Kotlin source analysis for Craft Anything.
//!
//! Everything here is static and runs nothing. There is no Kotlin parser in this workspace, so
//! facts come from a hand-rolled token scanner (like the JavaScript crate's fallback reader,
//! but the only reader Kotlin gets): package and imports, class/object/interface declarations
//! with their supertypes, function declarations with modifiers and annotations, call sites by
//! name, annotation uses, and string literals with the URL-shaped ones flagged.
//!
//! What that read cannot see, stated plainly: no types are solved, so a call's receiver type
//! is unknown and same-named calls on different objects are told apart only by the chain as
//! written; code inside string templates (`${…}`) is not tokenized; trailing-lambda calls
//! (`run { … }`) are not call sites; properties are not facts of their own (a literal that
//! initialises one is still recorded, with the property's name); and function spans for
//! expression bodies are approximate, ending at the next sibling declaration. Facts say what
//! the tokens support and no more.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

pub mod facts;
pub mod lex;
pub mod model;
pub mod util;

pub use model::*;

/// Bounds for one source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Most tokens the scanner produces.
    pub max_tokens: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Limits { max_tokens: 20_000_000 }
    }
}

/// Analyse one Kotlin source. Never fails: the scanner is forgiving, and the facts say how
/// they were obtained (`mode: token-scan`).
pub fn analyze(path: &str, src: &str, limits: &Limits) -> KotlinFacts {
    let _ = path;
    let mut facts = facts::extract(src, limits);
    facts.bytes = src.len();
    facts
}

#[cfg(test)]
mod tests;
