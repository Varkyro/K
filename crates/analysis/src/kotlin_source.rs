//! Kotlin sources in source and application graphs: dispatch by extension, and the projection
//! of token-scan facts into the graph rows the rebuild ledger reads (endpoints, storage,
//! effects, native modules).
//!
//! The projection canonicalises Kotlin APIs the way the JavaScript reader canonicalises its
//! own (a `File.writeText` call becomes `fs.write`, a `ProcessBuilder` becomes
//! `child_process.spawn`), and keeps the name as written on every row as `kotlin_api`, so the
//! canonicalisation is never the only record. The mapping is by call name, gated where a bare
//! name is ambiguous: file calls are only mapped when the file also reaches for `java.io` (an
//! import or a `File(…)` construction), because a token scan cannot know a receiver's type.

use craft_anything_kotlin as kotlin;
use serde_json::{Value, json};

/// Whether `path` names a Kotlin source (`.kt` or a `.kts` script).
pub fn is_kotlin(path: &str) -> bool {
    let l = path.to_ascii_lowercase();
    l.ends_with(".kt") || l.ends_with(".kts")
}

/// A function's name qualified by its enclosing declaration (`Outer.Inner.load`).
pub fn qualified_name(f: &kotlin::FunctionFact) -> String {
    match &f.parent {
        Some(p) => format!("{p}.{}", f.name),
        None => f.name.clone(),
    }
}

/// One endpoint row, before it is dressed as graph JSON.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndpointRow {
    pub url: String,
    pub method: Option<String>,
    /// `kotlin-url` for a URL literal in the code, `retrofit` for a Retrofit annotation.
    pub api: String,
    pub literal: bool,
    pub line: u32,
    pub function: Option<String>,
}

impl EndpointRow {
    pub fn to_json(&self, module: &str, role: &str) -> Value {
        json!({"url": self.url, "method": self.method, "api": self.api, "literal": self.literal, "module": module, "line": self.line, "function": self.function, "role": role})
    }
}

/// One storage or side-effect row, before it is dressed as graph JSON.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiRow {
    /// Canonical API path (`fs.write`, `child_process.spawn`, …).
    pub api: String,
    /// The call as written in the Kotlin source.
    pub kotlin_api: String,
    pub line: u32,
    pub function: Option<String>,
}

impl ApiRow {
    pub fn to_json(&self, module: &str, role: &str) -> Value {
        json!({"api": self.api, "arg": Value::Null, "module": module, "line": self.line, "function": self.function, "role": role, "kotlin_api": self.kotlin_api})
    }
}

/// What one Kotlin file contributes to an application graph.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Projection {
    pub endpoints: Vec<EndpointRow>,
    pub storage: Vec<ApiRow>,
    pub effects: Vec<ApiRow>,
    /// Libraries named in `System.loadLibrary("…")` calls.
    pub native_modules: Vec<String>,
}

const HTTP_ANNOTATIONS: &[&str] = &["GET", "POST", "PUT", "DELETE", "PATCH", "HEAD", "OPTIONS"];

/// Project one file's facts into graph rows.
pub fn project(facts: &kotlin::KotlinFacts) -> Projection {
    let mut p = Projection::default();
    // Endpoints: URL literals (one row per distinct URL per file; the first site wins), and
    // Retrofit-style HTTP annotations with a literal path.
    let mut seen_urls: Vec<&str> = Vec::new();
    for s in facts.strings.iter().filter(|s| s.endpoint) {
        if seen_urls.contains(&s.value.as_str()) {
            continue;
        }
        seen_urls.push(s.value.as_str());
        p.endpoints.push(EndpointRow {
            url: s.value.clone(),
            method: None,
            api: "kotlin-url".to_string(),
            literal: !s.interpolated,
            line: s.line,
            function: s.function.clone(),
        });
    }
    for a in facts.annotations.iter().filter(|a| HTTP_ANNOTATIONS.contains(&a.name.as_str())) {
        if let Some(arg) = &a.arg {
            p.endpoints.push(EndpointRow {
                url: arg.clone(),
                method: Some(a.name.clone()),
                api: "retrofit".to_string(),
                literal: true,
                line: a.line,
                function: function_at(facts, a.offset),
            });
        }
    }
    // Side effects and storage, from call names.
    let has_io =
        facts.imports.iter().any(|i| i.path.starts_with("java.io.") || i.path.starts_with("java.nio.file.")) || facts.calls.iter().any(|c| c.name == "File");
    let has_runtime = facts.calls.iter().any(|c| c.name == "getRuntime");
    for c in &facts.calls {
        let row = |api: &str| ApiRow { api: api.to_string(), kotlin_api: c.path.clone(), line: c.line, function: c.function.clone() };
        match c.name.as_str() {
            "writeText" | "writeBytes" if has_io => p.storage.push(row("fs.write")),
            "appendText" if has_io => p.storage.push(row("fs.append")),
            "readText" | "readBytes" | "readLines" if has_io => p.storage.push(row("fs.read")),
            "mkdirs" | "createNewFile" if has_io => p.storage.push(row("fs.mkdir")),
            "copyTo" if has_io => p.storage.push(row("fs.copy")),
            "renameTo" if has_io => p.storage.push(row("fs.rename")),
            "delete" if has_io => p.storage.push(row("fs.unlink")),
            "getSharedPreferences" => p.storage.push(row("preferences.open")),
            "ProcessBuilder" => p.effects.push(row("child_process.spawn")),
            "exec" if has_runtime => p.effects.push(row("child_process.exec")),
            "openConnection" => p.effects.push(row("http.openConnection")),
            "loadLibrary" => {
                if let Some(s) = facts.strings.iter().find(|s| s.offset > c.offset && s.offset < c.offset + 160)
                    && !p.native_modules.contains(&s.value)
                {
                    p.native_modules.push(s.value.clone());
                }
            }
            _ => {}
        }
    }
    p
}

/// The qualified name of the function whose span holds `offset`, when there is one.
fn function_at(facts: &kotlin::KotlinFacts, offset: u32) -> Option<String> {
    let mut best: Option<&kotlin::FunctionFact> = None;
    for f in &facts.functions {
        if offset >= f.start && offset < f.end && best.is_none_or(|b| f.end - f.start <= b.end - b.start) {
            best = Some(f);
        }
    }
    best.map(qualified_name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::js_app::{AppFile, AppInput, AppOptions, analyze_application};
    use crate::js_ledger::candidate_expectations;

    const SAMPLE: &str = r#"package com.example.app

import java.io.File

class Store(private val dir: File) {
    fun save(text: String) {
        val node = File(dir, "notes.txt")
        node.writeText(text)
    }

    fun wipe() {
        ProcessBuilder("rm", "-rf", dir.absolutePath).start()
    }

    companion object {
        const val BASE = "https://api.example.test/v1"
        init {
            System.loadLibrary("store_native")
        }
    }
}
"#;

    #[test]
    fn projection_maps_calls_and_literals() {
        let facts = kotlin::analyze("Store.kt", SAMPLE, &kotlin::Limits::default());
        let p = project(&facts);
        assert!(p.endpoints.iter().any(|e| e.url == "https://api.example.test/v1" && e.api == "kotlin-url"));
        assert!(p.storage.iter().any(|r| r.api == "fs.write" && r.kotlin_api == "node.writeText"), "{:?}", p.storage);
        assert!(p.effects.iter().any(|r| r.api == "child_process.spawn"));
        assert_eq!(p.native_modules, ["store_native"]);
    }

    #[test]
    fn kotlin_tree_reaches_the_ledger() {
        let input = AppInput {
            label: "sample".to_string(),
            format: "directory".to_string(),
            files: vec![AppFile { path: "src/Store.kt".to_string(), bytes: SAMPLE.as_bytes().to_vec() }],
            listing: vec![("src/Store.kt".to_string(), SAMPLE.len() as u64)],
            notes: Vec::new(),
        };
        let g = analyze_application(&input, &AppOptions::default(), &|| false).expect("graph");
        let module = g.modules.iter().find(|m| m.path == "src/Store.kt").expect("kotlin module in graph");
        assert_eq!(module.kind, "kotlin");
        assert!(module.functions.iter().any(|f| f == "Store.save"), "functions: {:?}", module.functions);
        assert!(g.endpoints.iter().any(|e| e["url"] == "https://api.example.test/v1"));
        assert!(g.storage.iter().any(|r| r["api"] == "fs.write"));
        assert!(g.native_modules.iter().any(|n| n["name"] == "store_native"));
        let expectations = candidate_expectations(&g);
        assert!(expectations.iter().any(|e| e.layer == "network" && e.target.contains("api.example.test")), "expectations: {:?}", expectations.len());
        assert!(expectations.iter().any(|e| e.layer == "storage"), "expectations: {:?}", expectations.len());
        assert!(expectations.iter().any(|e| e.layer == "native" && e.target == "native:store_native"));
    }
}
