//! Facts from tokens: package, imports, declarations, functions, calls and literals.
//!
//! The pass is a single scan with a brace-counted scope stack. It knows the shapes Kotlin
//! declarations are written in (modifiers, annotations, primary constructors, supertype lists,
//! receiver types) and reads those shapes off the token stream; it does not build a syntax
//! tree, so anything the shapes don't cover is read approximately or not at all. The crate docs
//! list the known gaps.

use crate::lex::{TokKind, Token, decode_string, tokenize};
use crate::model::*;
use crate::util::{LineIndex, push_unique, sha256_hex};
use std::collections::HashSet;

const MODIFIERS: &[&str] = &[
    "abstract",
    "actual",
    "annotation",
    "companion",
    "const",
    "data",
    "enum",
    "expect",
    "external",
    "final",
    "infix",
    "inline",
    "inner",
    "internal",
    "lateinit",
    "open",
    "operator",
    "out",
    "override",
    "private",
    "protected",
    "public",
    "reified",
    "sealed",
    "suspend",
    "tailrec",
    "value",
    "vararg",
];

/// Words that start statements or declarations and are never call heads or callee names.
const KEYWORDS: &[&str] = &[
    "as",
    "break",
    "class",
    "continue",
    "do",
    "else",
    "false",
    "for",
    "fun",
    "if",
    "in",
    "interface",
    "is",
    "null",
    "object",
    "package",
    "return",
    "super",
    "this",
    "throw",
    "true",
    "try",
    "typealias",
    "typeof",
    "val",
    "var",
    "when",
    "while",
    "import",
    "by",
    "constructor",
    "init",
    "get",
    "set",
    "where",
    "field",
    "property",
    "receiver",
    "param",
    "file",
    "finally",
    "catch",
];

const MAX_STRINGS: usize = 5_000;
const MAX_VALUES: usize = 500;
/// How far ahead a declaration header may run before we stop looking for its body.
const HEADER_SCAN: usize = 400;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ScopeKind {
    Decl,
    Fun,
}

struct Scope {
    /// Qualified name; empty for an unnamed object, which is transparent to naming.
    name: String,
    kind: ScopeKind,
    /// Brace depth inside the body; the scope ends when depth drops below this.
    body_depth: usize,
    /// Index into `declarations` or `functions`, by kind.
    index: usize,
    /// Expression-body function (`fun f() = …`): ends at the next sibling declaration.
    expr_body: bool,
}

/// A declaration whose header was read and whose body brace is still ahead.
struct Pending {
    brace_index: usize,
    scope: Scope,
}

struct Ctx<'a> {
    toks: &'a [Token<'a>],
    lines: &'a LineIndex,
    /// Token indices that name declarations or annotations: never call heads.
    skip_calls: HashSet<usize>,
    scopes: Vec<Scope>,
    pending: Vec<Pending>,
    depth: usize,
}

impl<'a> Ctx<'a> {
    fn text(&self, i: usize) -> &'a str {
        self.toks.get(i).map_or("", |t| t.text)
    }

    fn kind(&self, i: usize) -> Option<TokKind> {
        self.toks.get(i).map(|t| t.kind)
    }

    fn is_punct(&self, i: usize, p: &str) -> bool {
        self.kind(i) == Some(TokKind::Punct) && self.text(i) == p
    }

    fn is_ident(&self, i: usize, s: &str) -> bool {
        self.kind(i) == Some(TokKind::Ident) && self.text(i) == s
    }

    fn line(&self, i: usize) -> u32 {
        self.toks.get(i).map_or(0, |t| self.lines.line(u32::try_from(t.offset).unwrap_or(u32::MAX)))
    }

    fn offset(&self, i: usize) -> u32 {
        self.toks.get(i).map_or(0, |t| u32::try_from(t.offset).unwrap_or(u32::MAX))
    }

    /// Qualified name of the innermost enclosing type declaration (skipping unnamed scopes).
    fn parent_name(&self) -> Option<String> {
        self.scopes.iter().rev().find(|s| s.kind == ScopeKind::Decl && !s.name.is_empty()).map(|s| s.name.clone())
    }

    fn qualify(&self, name: &str) -> String {
        match self.parent_name() {
            Some(p) => format!("{p}.{name}"),
            None => name.to_string(),
        }
    }

    /// End every open expression-body scope that a sibling declaration at the current depth
    /// terminates.
    fn close_expr_scopes(&mut self, facts: &mut KotlinFacts, at: usize) {
        while let Some(top) = self.scopes.last() {
            if !(top.expr_body && top.body_depth >= self.depth) {
                break;
            }
            let Some(s) = self.scopes.pop() else { break };
            finish_function(facts, s.index, self.line(at), self.offset(at));
        }
    }

    /// Pop scopes whose body the just-closed brace ended, finishing their facts.
    fn pop_closed_scopes(&mut self, facts: &mut KotlinFacts, at: usize) {
        while let Some(top) = self.scopes.last() {
            if top.body_depth <= self.depth {
                break;
            }
            let Some(s) = self.scopes.pop() else { break };
            match s.kind {
                ScopeKind::Decl => {
                    if let Some(d) = facts.declarations.get_mut(s.index) {
                        d.end_line = self.line(at);
                    }
                }
                ScopeKind::Fun => finish_function(facts, s.index, self.line(at), self.offset(at)),
            }
        }
    }
}

fn finish_function(facts: &mut KotlinFacts, index: usize, end_line: u32, end: u32) {
    if let Some(f) = facts.functions.get_mut(index)
        && f.end_line == 0
    {
        f.end_line = end_line;
        f.end = end;
    }
}

/// Skip a balanced run starting at the opening token `open` at index `i`; returns the index
/// just past the matching close, or the end of input.
fn skip_balanced(toks: &[Token<'_>], mut i: usize, open: &str, close: &str) -> usize {
    let mut depth = 0usize;
    while i < toks.len() {
        let t = toks[i];
        if t.kind == TokKind::Punct && t.text == open {
            depth += 1;
        } else if t.kind == TokKind::Punct && t.text == close {
            depth -= 1;
            if depth == 0 {
                return i + 1;
            }
        }
        i += 1;
    }
    i
}

/// Skip a `<…>` type-parameter or type-argument run starting at index `i` (which holds `<`).
fn skip_angles(toks: &[Token<'_>], mut i: usize) -> usize {
    let mut depth = 0usize;
    let cap = i + HEADER_SCAN;
    while i < toks.len() && i < cap {
        let t = toks[i];
        if t.kind == TokKind::Punct {
            match t.text {
                "<" => depth += 1,
                ">" => {
                    depth -= 1;
                    if depth == 0 {
                        return i + 1;
                    }
                }
                "{" | "}" | ";" | "=" => break,
                _ => {}
            }
        }
        i += 1;
    }
    i
}

/// Read a dotted identifier chain starting at `i`: returns the segments and the index past it.
fn read_chain(toks: &[Token<'_>], mut i: usize) -> (Vec<String>, usize) {
    let mut segs = Vec::new();
    while toks.get(i).is_some_and(|t| t.kind == TokKind::Ident) {
        segs.push(toks[i].text.to_string());
        if toks.get(i + 1).is_some_and(|t| t.kind == TokKind::Punct && t.text == ".") && toks.get(i + 2).is_some_and(|t| t.kind == TokKind::Ident) {
            i += 2;
        } else {
            i += 1;
            break;
        }
    }
    (segs, i)
}

/// Modifiers and annotations written directly before the token at `kw`, found by walking
/// backwards over modifier words and annotation uses. Bounded, and stops at anything else.
fn look_back(ctx: &Ctx<'_>, kw: usize) -> (Vec<String>, Vec<String>) {
    let mut modifiers = Vec::new();
    let mut annotations = Vec::new();
    let mut j = kw;
    let mut steps = 0usize;
    while j > 0 && steps < 64 {
        steps += 1;
        let prev = j - 1;
        if ctx.kind(prev) == Some(TokKind::Ident) && MODIFIERS.contains(&ctx.text(prev)) {
            modifiers.push(ctx.text(prev).to_string());
            j = prev;
            continue;
        }
        if ctx.is_punct(prev, ")") {
            // An annotation with arguments: find its opening paren, then its `@`.
            let mut depth = 0usize;
            let mut k = prev;
            let mut open = None;
            while k > 0 {
                k -= 1;
                if ctx.is_punct(k, ")") {
                    depth += 1;
                } else if ctx.is_punct(k, "(") {
                    if depth == 0 {
                        open = Some(k);
                        break;
                    }
                    depth -= 1;
                }
            }
            let Some(open) = open else { break };
            let mut name_at = open;
            while name_at > 0 && (ctx.kind(name_at - 1) == Some(TokKind::Ident) || ctx.is_punct(name_at - 1, ".")) {
                name_at -= 1;
            }
            if name_at > 0 && ctx.is_punct(name_at - 1, "@") {
                if let Some(last) = (name_at..open).rev().find(|&x| ctx.kind(x) == Some(TokKind::Ident)) {
                    annotations.push(ctx.text(last).to_string());
                }
                j = name_at - 1;
                continue;
            }
            break;
        }
        if ctx.kind(prev) == Some(TokKind::Ident) && prev > 0 && ctx.is_punct(prev - 1, "@") {
            annotations.push(ctx.text(prev).to_string());
            j = prev - 1;
            continue;
        }
        break;
    }
    modifiers.reverse();
    annotations.reverse();
    (modifiers, annotations)
}

/// The result of reading one declaration header without consuming the main scan.
struct Header {
    brace_index: Option<usize>,
    /// For an expression-body function, the index of its `=`.
    expr_index: Option<usize>,
}

/// Read a `class` / `interface` / `object` header starting at keyword index `kw`. Pushes the
/// declaration (when it has a name) and marks its name token as never-a-call.
fn read_type_header(ctx: &mut Ctx<'_>, kw: usize, facts: &mut KotlinFacts) -> Header {
    let keyword = ctx.text(kw);
    let (modifiers, annotations) = look_back(ctx, kw);
    let mut j = kw + 1;
    let mut name: Option<String> = None;
    if keyword == "object" {
        if ctx.kind(j) == Some(TokKind::Ident) && !KEYWORDS.contains(&ctx.text(j)) {
            name = Some(ctx.text(j).to_string());
            ctx.skip_calls.insert(j);
            j += 1;
        } else if modifiers.iter().any(|m| m == "companion") {
            name = Some("Companion".to_string());
        }
    } else if ctx.kind(j) == Some(TokKind::Ident) {
        name = Some(ctx.text(j).to_string());
        ctx.skip_calls.insert(j);
        j += 1;
    }
    // Type parameters.
    if ctx.is_punct(j, "<") {
        j = skip_angles(ctx.toks, j);
    }
    // Primary constructor: `constructor (…)` or a bare `(…)`.
    if ctx.is_ident(j, "constructor") && ctx.is_punct(j + 1, "(") {
        j = skip_balanced(ctx.toks, j + 1, "(", ")");
    } else if ctx.is_punct(j, "(") {
        j = skip_balanced(ctx.toks, j, "(", ")");
    }
    // Supertypes after `:`.
    let mut supertypes = Vec::new();
    if ctx.is_punct(j, ":") {
        j += 1;
        let cap = j + HEADER_SCAN;
        while j < ctx.toks.len() && j < cap {
            if ctx.is_punct(j, "{") || ctx.is_ident(j, "by") || ctx.is_ident(j, "where") {
                break;
            }
            if ctx.kind(j) != Some(TokKind::Ident) {
                break;
            }
            let (segs, next) = read_chain(ctx.toks, j);
            if let Some(last) = segs.last() {
                supertypes.push(last.clone());
            }
            j = next;
            if ctx.is_punct(j, "<") {
                j = skip_angles(ctx.toks, j);
            }
            if ctx.is_punct(j, "(") {
                j = skip_balanced(ctx.toks, j, "(", ")");
            }
            if ctx.is_punct(j, ",") {
                j += 1;
                continue;
            }
            break;
        }
        // A `by` delegate or `where` clause may sit between the list and the body brace.
        if ctx.is_ident(j, "by") || ctx.is_ident(j, "where") {
            let cap = j + HEADER_SCAN;
            while j < ctx.toks.len() && j < cap && !ctx.is_punct(j, "{") {
                j += 1;
            }
        }
    }
    let brace_index = if ctx.is_punct(j, "{") { Some(j) } else { None };
    let kind = if keyword == "interface" {
        "interface"
    } else if keyword == "object" {
        "object"
    } else if modifiers.iter().any(|m| m == "enum") {
        "enum-class"
    } else if modifiers.iter().any(|m| m == "data") {
        "data-class"
    } else if modifiers.iter().any(|m| m == "sealed") {
        "sealed-class"
    } else if modifiers.iter().any(|m| m == "annotation") {
        "annotation-class"
    } else if modifiers.iter().any(|m| m == "value") {
        "value-class"
    } else {
        "class"
    };
    if let Some(n) = &name {
        facts.declarations.push(Declaration {
            name: n.clone(),
            kind: kind.to_string(),
            modifiers,
            annotations,
            supertypes,
            parent: ctx.parent_name(),
            line: ctx.line(kw),
            end_line: ctx.line(kw),
        });
    }
    Header { brace_index, expr_index: None }
}

/// Read a `fun` header starting at keyword index `kw`. Pushes the function and marks its name
/// token as never-a-call.
fn read_fun_header(ctx: &mut Ctx<'_>, kw: usize, facts: &mut KotlinFacts) -> Header {
    let (modifiers, annotations) = look_back(ctx, kw);
    let mut j = kw + 1;
    if ctx.is_punct(j, "<") {
        j = skip_angles(ctx.toks, j);
    }
    // Receiver and name: a dotted chain whose last segment is the name, a bare name, an
    // operator symbol, or nothing (an anonymous function).
    let mut name: Option<String> = None;
    if ctx.is_punct(j, "(") {
        name = None;
    } else if ctx.kind(j) == Some(TokKind::Ident) {
        let (segs, next) = read_chain(ctx.toks, j);
        if let Some(last) = segs.last() {
            name = Some(last.clone());
            ctx.skip_calls.insert(next - 1);
        }
        j = next;
        // Generic receiver: `fun List<Int>.foo()`.
        if ctx.is_punct(j, "<") {
            j = skip_angles(ctx.toks, j);
            if ctx.is_punct(j, ".") && ctx.kind(j + 1) == Some(TokKind::Ident) {
                name = Some(ctx.text(j + 1).to_string());
                ctx.skip_calls.insert(j + 1);
                j += 2;
            }
        }
    } else if ctx.kind(j) == Some(TokKind::Punct) && ctx.is_punct(j + 1, "(") {
        name = Some(ctx.text(j).to_string());
        j += 1;
    }
    if ctx.is_punct(j, "(") {
        j = skip_balanced(ctx.toks, j, "(", ")");
    }
    // Return type up to the body: `{` starts a block body, `=` an expression body; a sibling
    // declaration keyword or a closing brace means there is no body.
    let mut brace_index = None;
    let mut expr_index = None;
    {
        let cap = (j + HEADER_SCAN).min(ctx.toks.len());
        let mut k = j;
        let mut parens = 0usize;
        while k < cap {
            if ctx.is_punct(k, "(") || ctx.is_punct(k, "[") {
                parens += 1;
            } else if ctx.is_punct(k, ")") || ctx.is_punct(k, "]") {
                parens = parens.saturating_sub(1);
            } else if parens == 0 && ctx.is_punct(k, "{") {
                brace_index = Some(k);
                break;
            } else if parens == 0 && ctx.is_punct(k, "=") {
                expr_index = Some(k);
                break;
            } else if parens == 0
                && (ctx.is_punct(k, "}")
                    || ctx.is_punct(k, ";")
                    || (ctx.kind(k) == Some(TokKind::Ident)
                        && matches!(ctx.text(k), "class" | "interface" | "object" | "fun" | "val" | "var" | "package" | "import")))
            {
                break;
            }
            k += 1;
        }
    }
    let parent = ctx.parent_name();
    facts.functions.push(FunctionFact {
        name: name.unwrap_or_else(|| format!("<anonymous@{}>", ctx.line(kw))),
        modifiers,
        annotations,
        parent,
        line: ctx.line(kw),
        end_line: 0,
        start: ctx.offset(kw),
        end: 0,
        calls: Vec::new(),
        strings: Vec::new(),
    });
    Header { brace_index, expr_index }
}

/// Extract the facts of one Kotlin source.
pub fn extract(src: &str, limits: &crate::Limits) -> KotlinFacts {
    let lines = LineIndex::new(src);
    let (tokens, cut) = tokenize(src, limits.max_tokens);
    let mut facts = KotlinFacts { mode: "token-scan".to_string(), lines: lines.count(), ..Default::default() };
    if cut {
        facts.truncated.push("tokens".to_string());
    }
    // Fingerprint: token kinds plus punctuation text; names and literals are left out.
    let mut sig = String::with_capacity(tokens.len() * 2);
    for t in &tokens {
        match t.kind {
            TokKind::Ident => sig.push_str("i;"),
            TokKind::Str => sig.push_str("s;"),
            TokKind::CharLit => sig.push_str("c;"),
            TokKind::Number => sig.push_str("n;"),
            TokKind::Comment => {}
            TokKind::Punct => {
                sig.push_str(t.text);
                sig.push(';');
            }
        }
    }
    facts.fingerprint = Some(sha256_hex(sig.as_bytes()));

    let mut ctx = Ctx { toks: &tokens, lines: &lines, skip_calls: HashSet::new(), scopes: Vec::new(), pending: Vec::new(), depth: 0 };

    // Package and imports: a flat scan; both live at the top of the file by language rule.
    let mut i = 0usize;
    while i < tokens.len() {
        if tokens[i].kind == TokKind::Ident && tokens[i].text == "package" && (i == 0 || !ctx.is_punct(i - 1, ".")) {
            let (segs, _) = read_chain(&tokens, i + 1);
            if !segs.is_empty() {
                facts.package = Some(segs.join("."));
            }
        }
        if tokens[i].kind == TokKind::Ident && tokens[i].text == "import" {
            let (segs, mut next) = read_chain(&tokens, i + 1);
            let mut wildcard = false;
            if ctx.is_punct(next, ".") && ctx.text(next + 1) == "*" {
                wildcard = true;
                next += 2;
            }
            let mut alias = None;
            if ctx.is_ident(next, "as") && ctx.kind(next + 1) == Some(TokKind::Ident) {
                alias = Some(ctx.text(next + 1).to_string());
            }
            if !segs.is_empty() {
                facts.imports.push(ImportRef { path: segs.join("."), wildcard, alias, line: ctx.line(i), offset: ctx.offset(i) });
            }
        }
        i += 1;
    }

    // Main scan.
    let mut i = 0usize;
    while i < tokens.len() {
        let t = tokens[i];
        match t.kind {
            TokKind::Punct if t.text == "}" => {
                ctx.depth = ctx.depth.saturating_sub(1);
                ctx.pop_closed_scopes(&mut facts, i);
            }
            TokKind::Punct if t.text == "{" => {
                ctx.depth += 1;
                let mut n = 0;
                while n < ctx.pending.len() {
                    if ctx.pending[n].brace_index == i {
                        let p = ctx.pending.remove(n);
                        ctx.scopes.push(p.scope);
                    } else {
                        n += 1;
                    }
                }
            }
            TokKind::Punct if t.text == "@" => {
                record_annotation(&mut ctx, i, &mut facts);
            }
            TokKind::Str => {
                record_string(&mut ctx, i, &mut facts);
            }
            TokKind::Ident => {
                let prev_dot = i > 0 && (ctx.is_punct(i - 1, ".") || ctx.is_punct(i - 1, "?.") || ctx.is_punct(i - 1, "::"));
                match t.text {
                    "class" | "interface" | "object" if !prev_dot => {
                        ctx.close_expr_scopes(&mut facts, i);
                        let before = facts.declarations.len();
                        let header = read_type_header(&mut ctx, i, &mut facts);
                        if facts.declarations.len() > before {
                            let d = &facts.declarations[before];
                            let scope = Scope { name: ctx.qualify(&d.name), kind: ScopeKind::Decl, body_depth: ctx.depth + 1, index: before, expr_body: false };
                            match header.brace_index {
                                Some(b) => ctx.pending.push(Pending { brace_index: b, scope }),
                                None => {
                                    let line = ctx.line(i);
                                    if let Some(d) = facts.declarations.get_mut(before) {
                                        d.end_line = line;
                                    }
                                }
                            }
                        }
                    }
                    "fun" if !prev_dot => {
                        ctx.close_expr_scopes(&mut facts, i);
                        if ctx.is_ident(i + 1, "interface") {
                            // `fun interface` is a type declaration, not a function.
                            let before = facts.declarations.len();
                            let header = read_type_header(&mut ctx, i + 1, &mut facts);
                            if facts.declarations.len() > before {
                                let d = &facts.declarations[before];
                                let scope =
                                    Scope { name: ctx.qualify(&d.name), kind: ScopeKind::Decl, body_depth: ctx.depth + 1, index: before, expr_body: false };
                                if let Some(b) = header.brace_index {
                                    ctx.pending.push(Pending { brace_index: b, scope });
                                }
                            }
                        } else {
                            let before = facts.functions.len();
                            let header = read_fun_header(&mut ctx, i, &mut facts);
                            let d = &facts.functions[before];
                            let scope = Scope {
                                name: match &d.parent {
                                    Some(p) => format!("{p}.{}", d.name),
                                    None => d.name.clone(),
                                },
                                kind: ScopeKind::Fun,
                                body_depth: ctx.depth + 1,
                                index: before,
                                expr_body: header.expr_index.is_some(),
                            };
                            if let Some(b) = header.brace_index {
                                ctx.pending.push(Pending { brace_index: b, scope });
                            } else if header.expr_index.is_some() {
                                let mut s = scope;
                                s.body_depth = ctx.depth;
                                ctx.scopes.push(s);
                            } else if let Some(f) = facts.functions.get_mut(before) {
                                // No body (an interface or abstract declaration).
                                f.end_line = f.line;
                                f.end = f.start;
                            }
                        }
                    }
                    "typealias" if !prev_dot => {
                        ctx.close_expr_scopes(&mut facts, i);
                        if ctx.kind(i + 1) == Some(TokKind::Ident) {
                            facts.declarations.push(Declaration {
                                name: ctx.text(i + 1).to_string(),
                                kind: "typealias".to_string(),
                                modifiers: Vec::new(),
                                annotations: Vec::new(),
                                supertypes: Vec::new(),
                                parent: ctx.parent_name(),
                                line: ctx.line(i),
                                end_line: ctx.line(i),
                            });
                        }
                    }
                    "val" | "var" if !prev_dot => {
                        ctx.close_expr_scopes(&mut facts, i);
                    }
                    _ => {
                        record_call(&mut ctx, i, &mut facts);
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }
    // Anything still open ends at the last line.
    let last_line = lines.count();
    for d in &mut facts.declarations {
        if d.end_line == 0 {
            d.end_line = last_line;
        }
    }
    for f in &mut facts.functions {
        if f.end_line == 0 {
            f.end_line = last_line;
            f.end = u32::try_from(src.len()).unwrap_or(u32::MAX);
        }
    }
    attribute(&mut facts);
    facts
}

/// Attribute calls and strings to the innermost function whose span holds them, and fill each
/// function's own call and string lists from that attribution. A function with no body has an
/// empty span and owns nothing.
fn attribute(facts: &mut KotlinFacts) {
    let spans: Vec<(u32, u32, String)> = facts
        .functions
        .iter()
        .map(|f| {
            let q = match &f.parent {
                Some(p) => format!("{p}.{}", f.name),
                None => f.name.clone(),
            };
            (f.start, f.end, q)
        })
        .collect();
    let owner = |offset: u32| -> Option<String> {
        let mut best: Option<&(u32, u32, String)> = None;
        for s in &spans {
            if offset >= s.0 && offset < s.1 && best.is_none_or(|b| s.1 - s.0 <= b.1 - b.0) {
                best = Some(s);
            }
        }
        best.map(|s| s.2.clone())
    };
    for c in &mut facts.calls {
        c.function = owner(c.offset);
    }
    for s in &mut facts.strings {
        s.function = owner(s.offset);
    }
    for (fi, f) in facts.functions.iter_mut().enumerate() {
        let (start, end, _) = spans.get(fi).cloned().unwrap_or((0, 0, String::new()));
        let mut calls = Vec::new();
        let mut strings = Vec::new();
        for c in facts.calls.iter().filter(|c| c.offset >= start && c.offset < end) {
            push_unique(&mut calls, c.path.clone(), 200);
        }
        for s in facts.strings.iter().filter(|s| s.offset >= start && s.offset < end) {
            push_unique(&mut strings, s.value.clone(), 100);
        }
        f.calls = calls;
        f.strings = strings;
    }
}

/// Record an annotation use starting at the `@` at index `i`.
fn record_annotation(ctx: &mut Ctx<'_>, i: usize, facts: &mut KotlinFacts) {
    let (segs, next) = read_chain(ctx.toks, i + 1);
    let Some(last) = segs.last() else { return };
    let mut arg = None;
    let mut end = next;
    if ctx.is_punct(next, "(") {
        let close = skip_balanced(ctx.toks, next, "(", ")");
        for k in next..close {
            if ctx.kind(k) == Some(TokKind::Str) {
                let (value, _) = decode_string(ctx.text(k));
                arg = Some(value);
                break;
            }
        }
        end = close;
    }
    // The annotation's own tokens are not call sites.
    for k in i..end {
        ctx.skip_calls.insert(k);
    }
    facts.annotations.push(AnnotationUse { name: last.clone(), arg, line: ctx.line(i), offset: ctx.offset(i) });
}

/// Record a string literal at index `i`.
fn record_string(ctx: &mut Ctx<'_>, i: usize, facts: &mut KotlinFacts) {
    if facts.strings.len() >= MAX_STRINGS {
        if !facts.truncated.iter().any(|t| t == "strings") {
            facts.truncated.push("strings".to_string());
        }
        return;
    }
    let (value, interpolated) = decode_string(ctx.text(i));
    let endpoint = is_endpoint(&value);
    let assigned_to = if i >= 2 && ctx.is_punct(i - 1, "=") && ctx.kind(i - 2) == Some(TokKind::Ident) { Some(ctx.text(i - 2).to_string()) } else { None };
    push_unique(&mut facts.string_values, value.clone(), MAX_VALUES);
    facts.strings.push(StringFact { value, endpoint, interpolated, assigned_to, line: ctx.line(i), offset: ctx.offset(i), function: None });
}

fn is_endpoint(value: &str) -> bool {
    let Some((scheme, _)) = value.split_once("://") else { return false };
    !scheme.is_empty() && scheme.len() <= 12 && scheme.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
}

/// Record a call site when the identifier at `i` heads a chain ending in `(`.
fn record_call(ctx: &mut Ctx<'_>, i: usize, facts: &mut KotlinFacts) {
    if ctx.skip_calls.contains(&i) {
        return;
    }
    let head = ctx.text(i);
    if KEYWORDS.contains(&head) {
        return;
    }
    if i > 0 && (ctx.is_punct(i - 1, ".") || ctx.is_punct(i - 1, "?.") || ctx.is_punct(i - 1, "::") || ctx.is_punct(i - 1, "@")) {
        return;
    }
    let (segs, next) = read_chain(ctx.toks, i);
    if segs.is_empty() || !ctx.is_punct(next, "(") {
        return;
    }
    let name = segs.last().cloned().unwrap_or_default();
    if KEYWORDS.contains(&name.as_str()) {
        return;
    }
    facts.calls.push(CallSite { name, path: segs.join("."), line: ctx.line(i), offset: ctx.offset(i), function: None });
}
