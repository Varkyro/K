//! Tests on real Kotlin taken from the AndroidHarness fork (github.com/Sanuu7/AndroidHarness,
//! MIT), trimmed to the shape each test needs. File names in the comments are the fork paths
//! under `app/src/main/java/com/androidharness/app/`.

use super::*;

/// `llm/ProviderNetwork.kt`, trimmed from the fork file (34 lines there).
const PROVIDER_NETWORK: &str = r#"package com.androidharness.app.llm

import okhttp3.Authenticator
import okhttp3.Credentials
import okhttp3.OkHttpClient
import java.net.InetSocketAddress
import java.net.Proxy

/** Provider traffic only. A failed proxy never silently falls back to a direct connection. */
object ProviderNetwork {
    @Volatile var settings: (String?) -> ProviderProxy = { ProviderProxy() }

    fun selected(providerId: String?): ProviderProxy {
        val override = settings(providerId)
        val selected = if (override.mode == ProviderProxyMode.INHERIT) settings(null) else override
        require(selected.error() == null) { "Saved provider proxy is invalid. Review provider controls." }
        return selected
    }

    fun client(base: OkHttpClient, providerId: String?): OkHttpClient = configure(base, selected(providerId))

    internal fun configure(base: OkHttpClient, proxy: ProviderProxy): OkHttpClient {
        require(proxy.error() == null) { "Provider proxy is invalid." }
        if (proxy.mode == ProviderProxyMode.INHERIT) return base
        return base.newBuilder().proxy(route).proxyAuthenticator { _, response ->
            if (proxy.username.isEmpty() && proxy.password.isEmpty() || response.request.header("Proxy-Authorization") != null) null
            else response.request.newBuilder().header("Proxy-Authorization", Credentials.basic(proxy.username, proxy.password)).build()
        }.build()
    }
}
"#;

/// `tools/DoctorTool.kt`, the head of the file: a class with a multi-line primary
/// constructor, a supertype, and tool properties.
const DOCTOR_TOOL: &str = r#"package com.androidharness.app.tools

import okhttp3.OkHttpClient
import java.io.File

class DoctorTool(
    private val linuxEnv: LinuxEnvironmentManager,
    httpClient: OkHttpClient,
) : Tool {
    override val name = "doctor"
    override val description = "Run GitHub self-diagnostics"
    override val isReadOnly = true
}
"#;

/// `chatgpt/ChatGptProtocol.kt`, its endpoint constants, inside their object.
const CHATGPT_CONSTANTS: &str = r#"package com.androidharness.app.chatgpt

object ChatGptProtocol {
    const val ISSUER = "https://auth.openai.com"
    const val RESOURCE = "https://api.openai.com/v1"
    const val USAGE_URL = "https://chatgpt.com/settings/usage"
}
"#;

/// `ui/common/ChatGptUsageLimits.kt`, the head of a composable.
const COMPOSABLE: &str = r#"package com.androidharness.app.ui.common

@Composable
fun ChatGptUsageLimits(compact: Boolean = false) {
    val context = LocalContext.current
    Surface(shape = RoundedCornerShape(12.dp), color = MaterialTheme.colorScheme.surfaceContainerHigh) {
        Text("Usage for $compact")
    }
}

suspend fun loadLimits(client: OkHttpClient): String {
    return client.newCall(request).execute().body.string()
}
"#;

#[test]
fn provider_network_facts() {
    let f = analyze("ProviderNetwork.kt", PROVIDER_NETWORK, &Limits::default());
    assert_eq!(f.mode, "token-scan");
    assert_eq!(f.package.as_deref(), Some("com.androidharness.app.llm"));
    assert!(f.imports.iter().any(|i| i.path == "okhttp3.OkHttpClient"));
    assert!(f.imports.iter().any(|i| i.path == "java.net.Proxy"));
    let obj = f.declarations.iter().find(|d| d.name == "ProviderNetwork").expect("object declared");
    assert_eq!(obj.kind, "object");
    let names: Vec<&str> = f.functions.iter().map(|x| x.name.as_str()).collect();
    assert_eq!(names, ["selected", "client", "configure"]);
    let selected = f.functions.iter().find(|x| x.name == "selected").expect("selected fn");
    assert_eq!(selected.parent.as_deref(), Some("ProviderNetwork"));
    assert!(selected.strings.iter().any(|s| s.starts_with("Saved provider proxy is invalid")));
    let configure = f.functions.iter().find(|x| x.name == "configure").expect("configure fn");
    assert!(configure.modifiers.iter().any(|m| m == "internal"));
    assert!(configure.calls.iter().any(|c| c == "Credentials.basic"), "calls: {:?}", configure.calls);
    assert!(f.calls.iter().any(|c| c.path == "InetSocketAddress.createUnresolved" || c.name == "require"));
    assert!(f.annotations.iter().any(|a| a.name == "Volatile"));
    assert!(f.fingerprint.is_some());
}

#[test]
fn doctor_tool_class_and_name_property() {
    let f = analyze("DoctorTool.kt", DOCTOR_TOOL, &Limits::default());
    let cls = f.declarations.iter().find(|d| d.name == "DoctorTool").expect("class declared");
    assert_eq!(cls.kind, "class");
    assert_eq!(cls.supertypes, ["Tool"]);
    let name = f.strings.iter().find(|s| s.value == "doctor").expect("name literal");
    assert_eq!(name.assigned_to.as_deref(), Some("name"));
}

#[test]
fn endpoint_constants_are_flagged() {
    let f = analyze("ChatGptProtocol.kt", CHATGPT_CONSTANTS, &Limits::default());
    let endpoints: Vec<(&str, &str)> = f.strings.iter().filter(|s| s.endpoint).map(|s| (s.assigned_to.as_deref().unwrap_or(""), s.value.as_str())).collect();
    assert_eq!(
        endpoints,
        [("ISSUER", "https://auth.openai.com"), ("RESOURCE", "https://api.openai.com/v1"), ("USAGE_URL", "https://chatgpt.com/settings/usage")]
    );
}

#[test]
fn composable_and_suspend_functions() {
    let f = analyze("ChatGptUsageLimits.kt", COMPOSABLE, &Limits::default());
    let comp = f.functions.iter().find(|x| x.name == "ChatGptUsageLimits").expect("composable fn");
    assert!(comp.annotations.iter().any(|a| a == "Composable"), "annotations: {:?}", comp.annotations);
    let load = f.functions.iter().find(|x| x.name == "loadLimits").expect("suspend fn");
    assert!(load.modifiers.iter().any(|m| m == "suspend"));
    assert!(load.calls.iter().any(|c| c == "client.newCall"));
    let usage = f.strings.iter().find(|s| s.value.starts_with("Usage for")).expect("template literal");
    assert!(usage.interpolated);
    assert!(!usage.endpoint);
}

#[test]
fn hostile_input_does_not_panic() {
    for src in ["", "\"unterminated", "/* unclosed /* nested", "class", "fun", "'", "val x = \"\"\"raw", "```", "fun f() = "] {
        let f = analyze("x.kt", src, &Limits::default());
        assert_eq!(f.mode, "token-scan");
    }
    let cut = analyze("x.kt", "val a = 1\nval b = 2\nval c = 3", &Limits { max_tokens: 3 });
    assert!(cut.truncated.iter().any(|t| t == "tokens"));
}
