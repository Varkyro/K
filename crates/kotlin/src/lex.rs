//! A small, forgiving Kotlin tokenizer.
//!
//! It never fails: unterminated strings, chars and comments just end at the end of input. There
//! is no Kotlin parser in this workspace, so this scanner is the only reader Kotlin sources get;
//! the facts built on it are a token-level read, not a parse. Two Kotlin habits shape it: block
//! comments nest, and a string is one token even when it interpolates (`"Hello $name"`), so code
//! inside `${…}` is not tokenized.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokKind {
    Ident,
    Str,
    CharLit,
    Number,
    Punct,
    Comment,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token<'a> {
    pub kind: TokKind,
    /// Raw source text of the token (quotes included for strings and chars).
    pub text: &'a str,
    pub offset: usize,
}

/// Multi-character punctuation, longest first where one is a prefix of another. `>>` and `<<`
/// are deliberately absent: nested generics (`List<List<Int>>`) must lex as two `>` tokens so
/// the facts pass can balance angle brackets by counting.
const PUNCTS: &[&str] =
    &["...", "===", "!==", "..=", "?.", "::", "->", "..", "==", "!=", "<=", ">=", "&&", "||", "++", "--", "+=", "-=", "*=", "/=", "%=", "?:", "!!", "=>"];

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_' || b >= 0x80
}

fn is_ident_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b >= 0x80
}

/// Scan `src` into tokens. Returns the tokens and whether the token cap cut the scan short.
pub fn tokenize(src: &str, max_tokens: usize) -> (Vec<Token<'_>>, bool) {
    let bytes = src.as_bytes();
    let mut out: Vec<Token<'_>> = Vec::new();
    let mut i = 0usize;
    let mut truncated = false;
    while i < bytes.len() {
        if out.len() >= max_tokens {
            truncated = true;
            break;
        }
        let b = bytes[i];
        let start = i;
        match b {
            b' ' | b'\t' | b'\r' | b'\n' | 0x0b | 0x0c => {
                i += 1;
            }
            b'/' if bytes.get(i + 1) == Some(&b'/') => {
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
                out.push(Token { kind: TokKind::Comment, text: &src[start..i], offset: start });
            }
            b'/' if bytes.get(i + 1) == Some(&b'*') => {
                // Kotlin block comments nest.
                let mut depth = 0usize;
                while i < bytes.len() {
                    if bytes.get(i) == Some(&b'/') && bytes.get(i + 1) == Some(&b'*') {
                        depth += 1;
                        i += 2;
                    } else if bytes.get(i) == Some(&b'*') && bytes.get(i + 1) == Some(&b'/') {
                        depth -= 1;
                        i += 2;
                        if depth == 0 {
                            break;
                        }
                    } else {
                        i += 1;
                    }
                }
                out.push(Token { kind: TokKind::Comment, text: &src[start..i], offset: start });
            }
            b'"' if src[i..].starts_with("\"\"\"") => {
                // Raw string: no escapes; ends at the next triple quote.
                let body = &src[i + 3..];
                i = match body.find("\"\"\"") {
                    Some(j) => i + 3 + j + 3,
                    None => bytes.len(),
                };
                out.push(Token { kind: TokKind::Str, text: &src[start..i], offset: start });
            }
            b'"' => {
                i += 1;
                while i < bytes.len() {
                    match bytes[i] {
                        b'\\' => i = (i + 2).min(bytes.len()),
                        b'"' => {
                            i += 1;
                            break;
                        }
                        b'\n' => break,
                        _ => i += 1,
                    }
                }
                out.push(Token { kind: TokKind::Str, text: &src[start..i], offset: start });
            }
            b'\'' => match scan_char(bytes, i) {
                Some(end) => {
                    i = end;
                    out.push(Token { kind: TokKind::CharLit, text: &src[start..i], offset: start });
                }
                None => {
                    i += 1;
                    out.push(Token { kind: TokKind::Punct, text: &src[start..i], offset: start });
                }
            },
            b'`' => {
                // Backtick identifier: `weird name`.
                let body = &src[i + 1..];
                match body.find('`') {
                    Some(j) => {
                        i += 1 + j + 1;
                        out.push(Token { kind: TokKind::Ident, text: &src[start + 1..i - 1], offset: start });
                    }
                    None => {
                        i += 1;
                        out.push(Token { kind: TokKind::Punct, text: &src[start..i], offset: start });
                    }
                }
            }
            _ if is_ident_start(b) => {
                i += 1;
                while i < bytes.len() && is_ident_char(bytes[i]) {
                    i += 1;
                }
                out.push(Token { kind: TokKind::Ident, text: &src[start..i], offset: start });
            }
            _ if b.is_ascii_digit() => {
                i = scan_number(bytes, i);
                out.push(Token { kind: TokKind::Number, text: &src[start..i], offset: start });
            }
            _ => {
                let rest = &src[i..];
                let punct = PUNCTS.iter().find(|p| rest.starts_with(**p));
                match punct {
                    Some(p) => {
                        i += p.len();
                        out.push(Token { kind: TokKind::Punct, text: p, offset: start });
                    }
                    None => {
                        // One character, however wide it is in UTF-8.
                        let w = src[i..].chars().next().map_or(1, char::len_utf8);
                        i += w;
                        out.push(Token { kind: TokKind::Punct, text: &src[start..i], offset: start });
                    }
                }
            }
        }
    }
    (out, truncated)
}

/// End offset of a char literal starting at `start` (which holds `'`), or `None` when what
/// follows is not a plausible char literal, so the quote is read as punctuation instead.
fn scan_char(bytes: &[u8], start: usize) -> Option<usize> {
    let mut i = start + 1;
    if bytes.get(i) == Some(&b'\\') {
        i += 2;
        if bytes.get(i - 1) == Some(&b'u') {
            while i < bytes.len() && bytes[i].is_ascii_hexdigit() && i < start + 8 {
                i += 1;
            }
        }
    } else {
        // One character, however wide it is in UTF-8.
        if i >= bytes.len() || bytes[i] == b'\n' {
            return None;
        }
        let w = if bytes[i] >= 0xF0 {
            4
        } else if bytes[i] >= 0xE0 {
            3
        } else if bytes[i] >= 0xC0 {
            2
        } else {
            1
        };
        i += w;
    }
    if bytes.get(i) == Some(&b'\'') { Some(i + 1) } else { None }
}

fn scan_number(bytes: &[u8], start: usize) -> usize {
    let mut i = start;
    if bytes.get(i) == Some(&b'0') && matches!(bytes.get(i + 1), Some(b'x' | b'X' | b'b' | b'B')) {
        i += 2;
        while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
            i += 1;
        }
        return i;
    }
    while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
        i += 1;
    }
    if bytes.get(i) == Some(&b'.') && bytes.get(i + 1).is_some_and(u8::is_ascii_digit) {
        i += 1;
        while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
            i += 1;
        }
    }
    if matches!(bytes.get(i), Some(b'e' | b'E')) {
        let mut j = i + 1;
        if matches!(bytes.get(j), Some(b'+' | b'-')) {
            j += 1;
        }
        if bytes.get(j).is_some_and(u8::is_ascii_digit) {
            i = j;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
        }
    }
    while i < bytes.len() && matches!(bytes[i], b'L' | b'l' | b'f' | b'F' | b'u' | b'U') {
        i += 1;
    }
    i
}

/// Decode a string token's raw text into its value and whether it interpolates (`$name` or
/// `${…}` with an unescaped dollar). Raw strings (`"""…"""`) have no escapes but still
/// interpolate. Unterminated literals decode as whatever was scanned.
pub fn decode_string(raw: &str) -> (String, bool) {
    if let Some(body) = raw.strip_prefix("\"\"\"") {
        let body = body.strip_suffix("\"\"\"").unwrap_or(body);
        return (body.to_string(), has_interpolation(body));
    }
    let Some(body) = raw.strip_prefix('"') else {
        return (raw.to_string(), false);
    };
    let body = if body.len() > 1 && body.ends_with('"') { &body[..body.len() - 1] } else { body };
    let mut out = String::with_capacity(body.len());
    let mut interpolated = false;
    let mut chars = body.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some('b') => out.push('\u{8}'),
                Some('u') => {
                    let hex: String = chars.by_ref().take(4).collect();
                    if let Ok(n) = u32::from_str_radix(&hex, 16)
                        && let Some(ch) = char::from_u32(n)
                    {
                        out.push(ch);
                    }
                }
                Some(other) => out.push(other),
                None => out.push('\\'),
            },
            '$' => {
                if matches!(chars.peek(), Some(n) if *n == '{' || n.is_alphabetic() || *n == '_') {
                    interpolated = true;
                }
                out.push('$');
            }
            _ => out.push(c),
        }
    }
    (out, interpolated)
}

fn has_interpolation(body: &str) -> bool {
    let mut chars = body.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '$' && matches!(chars.peek(), Some(n) if *n == '{' || n.is_alphabetic() || *n == '_') {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(src: &str) -> Vec<(TokKind, &str)> {
        tokenize(src, 1000).0.iter().map(|t| (t.kind, t.text)).collect()
    }

    #[test]
    fn nested_block_comments_and_templates() {
        let src = "/* a /* b */ c */ val s = \"Hello $name and ${x.y}\" // tail";
        let toks = kinds(src);
        assert_eq!(toks[0].0, TokKind::Comment);
        assert!(toks.iter().any(|t| t.0 == TokKind::Str && t.1.contains("${x.y}")));
        let (value, interpolated) = decode_string("\"Hello $name\"");
        assert_eq!(value, "Hello $name");
        assert!(interpolated);
        let (raw_value, raw_interp) = decode_string("\"\"\"a \"quoted\" $x\"\"\"");
        assert_eq!(raw_value, "a \"quoted\" $x");
        assert!(raw_interp);
    }

    #[test]
    fn char_literals_and_backtick_idents() {
        let toks = kinds("val c = '\\n' val d = 'x' `fun name`()");
        assert_eq!(toks.iter().filter(|t| t.0 == TokKind::CharLit).count(), 2);
        assert!(toks.iter().any(|t| t.0 == TokKind::Ident && t.1 == "fun name"));
    }

    #[test]
    fn generics_lex_as_single_greater_tokens() {
        let toks = kinds("List<List<Int>>");
        assert_eq!(toks.iter().filter(|t| t.1 == ">").count(), 2);
    }
}
