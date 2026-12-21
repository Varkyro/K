//! Integration tests for the Kotlin reader: one source exercising every fact kind at once,
//! and determinism of the whole read. The sample is modelled on real files in the
//! AndroidHarness fork (`llm/` and `tools/` packages).

use craft_anything_kotlin::{Limits, analyze};

const SAMPLE: &str = r#"package com.androidharness.app.llm

import okhttp3.OkHttpClient
import okhttp3.Request
import java.io.File

interface Provider {
    suspend fun fetch(id: String): String
}

class FileProvider(private val dir: File, private val client: OkHttpClient) : Provider {
    override suspend fun fetch(id: String): String {
        val cached = File(dir, "$id.json")
        if (cached.exists()) return cached.readText()
        val request = Request.Builder().url("https://api.example.test/v1/items/$id").build()
        return client.newCall(request).execute().body.string()
    }
}

object ProviderDefaults {
    const val BASE = "https://api.example.test/v1"
    fun create(dir: File, client: OkHttpClient): Provider = FileProvider(dir, client)
}
"#;

#[test]
fn one_source_every_fact_kind() {
    let f = analyze("FileProvider.kt", SAMPLE, &Limits::default());
    assert_eq!(f.package.as_deref(), Some("com.androidharness.app.llm"));
    assert_eq!(f.imports.len(), 3);
    let kinds: Vec<(&str, &str)> = f.declarations.iter().map(|d| (d.name.as_str(), d.kind.as_str())).collect();
    assert_eq!(kinds, [("Provider", "interface"), ("FileProvider", "class"), ("ProviderDefaults", "object")]);
    let cls = f.declarations.iter().find(|d| d.name == "FileProvider").expect("class");
    assert_eq!(cls.supertypes, ["Provider"]);
    let fetch = f.functions.iter().find(|x| x.name == "fetch" && x.parent.as_deref() == Some("FileProvider")).expect("member fetch");
    assert!(fetch.modifiers.iter().any(|m| m == "suspend"));
    assert!(fetch.calls.iter().any(|c| c == "cached.readText"), "calls: {:?}", fetch.calls);
    assert!(fetch.calls.iter().any(|c| c == "Request.Builder"), "calls: {:?}", fetch.calls);
    let endpoints: Vec<&str> = f.strings.iter().filter(|s| s.endpoint).map(|s| s.value.as_str()).collect();
    assert_eq!(endpoints.len(), 2);
    assert!(endpoints.iter().any(|u| u.contains("api.example.test")));
    let declared = f.functions.iter().find(|x| x.name == "fetch" && x.parent.as_deref() == Some("Provider")).expect("interface fetch");
    assert!(declared.calls.is_empty(), "a body-less declaration owns no calls");
}

#[test]
fn the_read_is_deterministic() {
    let a = analyze("FileProvider.kt", SAMPLE, &Limits::default());
    let b = analyze("FileProvider.kt", SAMPLE, &Limits::default());
    assert_eq!(a, b);
    assert!(a.fingerprint.as_deref().is_some_and(|h| h.len() == 64));
}
