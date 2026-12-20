//! Read a pinned, public repository as inert reference text. Never unpack paths or run Git hooks.
use craft_anything_engine::workspace::Workspace;
use craft_anything_evidence::ToolError;
use craft_anything_formats::zip;
use serde_json::{Value, json};
use std::{path::Path, time::Duration};

pub use craft_anything_engine::workspace::REPOSITORY_REFERENCE as FILE;
/// A normal exit from a desktop version that ignores the request must never authorize sharing.
pub const APPROVED_EXIT: i32 = 42;

const MIB: usize = 1024 * 1024;

#[derive(Debug, PartialEq)]
pub struct Snapshot {
    pub repo: String,
    pub commit: String,
    pub license: String,
    pub count: usize,
    pub skipped: usize,
    data: Vec<u8>,
}

pub fn name(url: &str) -> Option<String> {
    let path = url.trim().strip_prefix("https://github.com/")?.trim_end_matches('/');
    let (owner, project) = path.split_once('/')?;
    let project = project.strip_suffix(".git").unwrap_or(project);
    if owner.len() > 39
        || project.len() > 100
        || !owner.starts_with(|c: char| c.is_ascii_alphanumeric())
        || !owner.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
        || project.trim_matches('.').is_empty()
        || !project.bytes().all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
    {
        return None;
    }
    Some(format!("{owner}/{project}"))
}

fn get(url: &str, limit: u64) -> Result<Vec<u8>, String> {
    let agent = ureq::Agent::config_builder()
        .user_agent(crate::http::USER_AGENT)
        .tls_config(craft_anything_engines::tls_config())
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(45)))
        .build()
        .new_agent();
    let mut response = agent.get(url).call().map_err(|e| e.to_string())?;
    match response.status().as_u16() {
        200 => response.body_mut().with_config().limit(limit).read_to_vec().map_err(|e| e.to_string()),
        403 | 429 => Err("Access denied or GitHub request limit reached. Try again later.".into()),
        404 => Err("Repository not found. Use the root URL of a public repository.".into()),
        code => Err(format!("Repository download failed (HTTP {code}). Check for a renamed or empty project.")),
    }
}

pub fn inspect(url: &str) -> Result<Snapshot, String> {
    let repo = name(url).ok_or("Use https://github.com/owner/project")?;
    let api = format!("https://api.github.com/repos/{repo}");
    let info: Value = serde_json::from_slice(&get(&api, MIB as u64)?).map_err(|e| e.to_string())?;
    let license = info["license"]["spdx_id"].as_str().unwrap_or("Unknown").to_owned();
    let head: Value = serde_json::from_slice(&get(&format!("{api}/commits/HEAD"), 8 * MIB as u64)?).map_err(|e| e.to_string())?;
    let commit = head["sha"].as_str().filter(|s| s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit())).ok_or("Invalid commit ID")?;
    let bytes = get(&format!("https://codeload.github.com/{repo}/zip/{commit}"), 20 * MIB as u64)?;
    collect(repo, commit, license, &bytes)
}

fn allowed(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    if lower.contains(['\\', ':'])
        || lower.chars().any(char::is_control)
        || lower.split('/').any(|p| p.is_empty() || p.starts_with('.') || matches!(p, "node_modules" | "vendor" | "target" | "dist" | "build" | "__pycache__"))
    {
        return false;
    }
    let file = lower.rsplit('/').next().unwrap_or_default();
    if ["credentials", "secrets", "package-lock.", "pnpm-lock."].iter().any(|s| file.starts_with(s)) {
        return false;
    }
    matches!(file, "license" | "copying" | "notice" | "makefile" | "dockerfile")
        || file.rsplit_once('.').is_some_and(|(_, ext)| {
            matches!(
                ext,
                "rs" | "go"
                    | "py"
                    | "js"
                    | "ts"
                    | "mjs"
                    | "cjs"
                    | "jsx"
                    | "tsx"
                    | "svelte"
                    | "vue"
                    | "css"
                    | "scss"
                    | "html"
                    | "md"
                    | "txt"
                    | "json"
                    | "toml"
                    | "yaml"
                    | "yml"
                    | "rb"
                    | "php"
                    | "java"
                    | "kt"
                    | "swift"
                    | "h"
                    | "cpp"
                    | "c"
                    | "hpp"
                    | "cs"
                    | "sql"
                    | "dart"
                    | "lua"
                    | "ex"
                    | "exs"
                    | "sh"
                    | "zig"
                    | "scala"
                    | "gradle"
                    | "xml"
                    | "graphql"
                    | "gd"
            )
        })
}

fn collect(repo: String, commit: &str, license: String, bytes: &[u8]) -> Result<Snapshot, String> {
    let archive = zip::parse(bytes, 25000).map_err(|e| e.to_string())?;
    if archive.truncated {
        return Err("Too many entries (25,000 maximum).".into());
    }
    let mut files = Vec::new();
    let mut total = 0;
    let mut skipped = 0;
    for entry in &archive.entries {
        if entry.is_dir {
            continue;
        }
        skipped += 1;
        let Some((_, path)) = entry.name.split_once('/') else { continue };
        if entry.special_kind().is_some() || entry.encrypted || entry.uncompressed_size > 256 * 1024 || !allowed(path) {
            continue;
        }
        let data = zip::read_entry(bytes, entry, 256 * 1024).map_err(|e| e.to_string())?;
        let Ok(text) = std::str::from_utf8(&data) else { continue };
        if text.contains('\0') {
            continue;
        }
        total += data.len() + path.len();
        if total > 4 * MIB {
            return Err("Over 4 MiB of reference text. Choose a smaller project.".into());
        }
        files.push(json!({"path":path, "text":text}));
        skipped -= 1;
    }
    if files.is_empty() {
        return Err("No supported text files found.".into());
    }
    let count = files.len();
    let data = serde_json::to_vec(&json!({"repository":repo,"commit":commit,"license":license,"skipped":skipped,"files":files})).map_err(|e| e.to_string())?;
    Ok(Snapshot { repo, commit: commit.to_owned(), license, count, skipped, data })
}

impl Snapshot {
    /// Desktop creation spans two frames. Persist a locked project until the UI confirms the review.
    pub fn create_pending(&self, parent: &Path, request: &str, fields: super::project::NewProjectFields<'_>) -> Result<Workspace, ToolError> {
        Workspace::pending_repository(parent, &self.repo, request, |m| fields.fill(m), &self.data)
    }

    pub fn confirm(&self, workspace: &Workspace) -> Result<Workspace, ToolError> {
        workspace.confirm_repository(&self.data)
    }

    pub fn create(&self, parent: &Path, request: &str, fields: super::project::NewProjectFields<'_>) -> Result<Workspace, ToolError> {
        Workspace::create_repository(parent, &self.repo, request, |m| fields.fill(m), &self.data)
    }
}

/// Exercise the real snapshot parser in downstream tests without a network request.
#[cfg(feature = "test-support")]
pub fn snapshot_for_test(bytes: &[u8]) -> Result<Snapshot, String> {
    collect("a/example".into(), "0123456789abcdef0123456789abcdef01234567", "MIT".into(), bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repository_migration_preserves_ordinary_starter_files() {
        let doc = br#"{"version":11,"name":"x","request":"x","target":{"kind":"none"},"created_ms":1,"updated_ms":1,"start_files":["src","README.md"]}"#;
        let manifest = craft_anything_engine::workspace::read_manifest(doc).unwrap();
        assert_eq!(manifest.version, craft_anything_engine::workspace::MANIFEST_VERSION);
        assert_eq!(manifest.start_files, ["src", "README.md"]);
        assert_eq!(json!(manifest)["start_files"], json!(["src", "README.md"]));
    }

    #[test]
    fn repository_addresses_are_public_roots_only() {
        assert_eq!(name("https://github.com/owner/project.git/").as_deref(), Some("owner/project"));
        for bad in [
            "http://github.com/o/r",
            "https://github.com@other.org/o/r",
            "https://github.com/o/..",
            "https://github.com/o/r/issues",
            "https://github.com/o/r?token=x",
        ] {
            assert!(name(bad).is_none());
        }
    }

    #[test]
    fn repository_skipped_binary_data_does_not_spend_the_text_budget() {
        let binary = vec![0; 256 * 1024];
        let names: Vec<_> = (0..17).map(|i| format!("repo/{i}.txt")).collect();
        let mut files: Vec<_> = names.iter().map(|name| (name.as_str(), binary.as_slice())).collect();
        files.push(("repo/main.rs", b"fn main() {}"));
        let bytes = craft_anything_testkit::electron::zip_stored(&files);
        let snapshot = collect("o/r".into(), "abc", "MIT".into(), &bytes).unwrap();
        assert_eq!((snapshot.count, snapshot.skipped), (1, names.len()));
    }

    #[test]
    fn repository_import_keeps_data_inert_and_separate() {
        let bytes = craft_anything_testkit::electron::zip_stored(&[
            ("repo/a.py", b"print(1)"),
            ("repo/../escape.py", b"x"),
            ("repo/.env.json", b"x"),
            ("repo/test.txt", b"a\0b"),
            ("repo/AGENTS.md", b"untrusted"),
        ]);
        let snapshot = collect("o/r".into(), "abc", "MIT".into(), &bytes).unwrap();
        assert_eq!((snapshot.count, snapshot.skipped), (2, 3));
        let tmp = tempfile::tempdir().unwrap();
        let fields = super::super::project::NewProjectFields { stack: Some("Python"), budget: 0., build_budget: None, generate_assets: false, builder: None };
        let ws = snapshot.create(tmp.path(), "Port it", fields).unwrap();
        assert!(!ws.root.join("AGENTS.md").exists());
        assert!(!tmp.path().join("escape.py").exists());
        assert_eq!(ws.manifest.stack, "Python");
        assert_eq!(ws.manifest.start_files, [FILE]);
        assert_eq!(std::fs::read(ws.root.join(FILE)).unwrap(), snapshot.data);
        let copy = ws.duplicate("Another version").unwrap();
        assert_eq!(copy.manifest.start_files, [FILE]);
        assert_eq!(std::fs::read(copy.root.join(FILE)).unwrap(), snapshot.data);
        assert!(copy.references().is_empty());
    }
}
