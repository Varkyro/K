//! Facts extracted from one Kotlin source. Plain serde data; every position is a 1-based line
//! plus a byte offset into the source we were given.
//!
//! These facts come from a token scan, not a parse (see the crate docs for what that misses), so
//! they carry declarations, calls and literals as written, with no type solving: a call's
//! receiver type is never known, and a function's `parent` is the innermost type declaration
//! whose braces contain it, as counted by the scanner.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportRef {
    /// The full dotted path as written (`kotlinx.coroutines.flow.Flow`).
    pub path: String,
    /// True for a wildcard import (`import a.b.*`).
    pub wildcard: bool,
    /// The `as` alias, when one is written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    pub line: u32,
    pub offset: u32,
}

/// A `class`, `interface`, `object` or `typealias` declaration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Declaration {
    pub name: String,
    /// `class`, `interface`, `object`, `data-class`, `sealed-class`, `enum-class`,
    /// `annotation-class`, `value-class` or `typealias`.
    pub kind: String,
    /// Modifier words written before the declaration (`data`, `private`, `companion`, …).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modifiers: Vec<String>,
    /// Annotation names written directly before the declaration.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub annotations: Vec<String>,
    /// Supertype names (last dotted segment) from the header, in written order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supertypes: Vec<String>,
    /// Innermost enclosing type declaration's qualified name, when nested.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    pub line: u32,
    pub end_line: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FunctionFact {
    /// Simple name as written (`load`, `get`, `plus` for an operator).
    pub name: String,
    /// Modifier words written before `fun` (`suspend`, `override`, `private`, …).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modifiers: Vec<String>,
    /// Annotation names written directly before the function (`Composable`, `GET`, …).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub annotations: Vec<String>,
    /// Innermost enclosing type declaration's qualified name, when the function is a member.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    pub line: u32,
    pub end_line: u32,
    pub start: u32,
    pub end: u32,
    /// Callee paths called from this function, in first-seen order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub calls: Vec<String>,
    /// String literals used directly in this function.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub strings: Vec<String>,
}

/// One call site: an identifier chain directly followed by `(`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallSite {
    /// Last segment of the callee chain (`writeText` in `file.writeText(…)`).
    pub name: String,
    /// The callee chain as written (`file.writeText`, `InetSocketAddress.createUnresolved`).
    pub path: String,
    pub line: u32,
    pub offset: u32,
    /// Innermost enclosing function (qualified name), when the call is inside one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub function: Option<String>,
}

/// One string literal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StringFact {
    /// The decoded value (escapes resolved; interpolation left as written).
    pub value: String,
    /// True when the value looks like an absolute URL (`scheme://…`).
    pub endpoint: bool,
    /// True when the literal interpolates (`$name` or `${…}`).
    pub interpolated: bool,
    /// The identifier on the left of `=` when the literal directly initialises it
    /// (`val name = "…"` gives `name`; `const val BASE = "…"` gives `BASE`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assigned_to: Option<String>,
    pub line: u32,
    pub offset: u32,
    /// Innermost enclosing function (qualified name), when the literal is inside one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub function: Option<String>,
}

/// One annotation use: `@Name` or `@Name(args)`, anywhere in the file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnnotationUse {
    /// Last segment of the annotation name (`GET`, `Composable`, `Volatile`).
    pub name: String,
    /// First string literal inside the argument list, when there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arg: Option<String>,
    pub line: u32,
    pub offset: u32,
}

/// Everything we learned from one source.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KotlinFacts {
    /// Always `token-scan`: there is no parser behind these facts.
    pub mode: String,
    pub bytes: usize,
    pub lines: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package: Option<String>,
    pub imports: Vec<ImportRef>,
    pub declarations: Vec<Declaration>,
    pub functions: Vec<FunctionFact>,
    pub calls: Vec<CallSite>,
    /// Every string literal, in source order (bounded; see `truncated`).
    pub strings: Vec<StringFact>,
    pub annotations: Vec<AnnotationUse>,
    /// Distinct string values, in first-seen order (bounded), for matching and search.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub string_values: Vec<String>,
    /// Name-insensitive structural fingerprint of the whole source (sha256 hex).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fingerprint: Option<String>,
    /// Lists cut short by a limit.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub truncated: Vec<String>,
}
