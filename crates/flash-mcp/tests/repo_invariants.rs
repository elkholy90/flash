//! Executable repository invariants replacing unstructured agent prose.
//!
//! Every mechanically checkable claim previously duplicated across `AGENTS.md`,
//! `CLAUDE.md`, `GEMINI.md`, `.cursorrules`, `agents/rust-auditor.md`,
//! `docs/RUST_QUALITY_GATE.md`, `docs/TOOL-CONTRACTS.md`, and
//! `crates/flash-core/src/retrieval/AGENTS.md` lives here as an automated test.

#![expect(
    clippy::expect_used,
    reason = "integration test assertions intentionally panic with context on invariant violations"
)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use flash_mcp::cognitive::CognitiveEngine;
use flash_mcp::protocol::types::JsonRpcRequest;
use flash_mcp::server::McpServer;
use flash_mcp::strata_memory;
use serde_json::{Value, json};
use tokio::sync::Mutex;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("flash-mcp lives two levels below workspace root")
        .to_path_buf()
}

#[test]
fn workspace_manifests_inherit_version_and_hygiene() {
    let root = repo_root();
    let root_toml =
        fs::read_to_string(root.join("Cargo.toml")).expect("read root workspace Cargo.toml");

    assert!(
        root_toml.contains("version = \"0.1.0\""),
        "workspace version must stay pinned to 0.1.0"
    );
    assert!(
        root_toml.contains("edition = \"2024\""),
        "workspace edition must stay 2024"
    );
    assert!(
        root_toml.contains("rust-version = \"1.100.1\""),
        "workspace MSRV must stay 1.100.1"
    );
    assert!(
        root_toml.contains("license = \"MIT\""),
        "workspace license must stay MIT"
    );
    assert!(
        !root_toml.contains("strata-crypto"),
        "dead crate strata-crypto must not return to workspace"
    );

    let crates_dir = root.join("crates");
    let mut member_count = 0usize;
    for entry in fs::read_dir(&crates_dir).expect("read crates/") {
        let entry = entry.expect("crates/ entry");
        let manifest_path = entry.path().join("Cargo.toml");
        if !manifest_path.is_file() {
            continue;
        }
        member_count += 1;
        let name = entry.file_name().to_string_lossy().into_owned();
        let text = fs::read_to_string(&manifest_path).expect("read member Cargo.toml");

        for required in [
            "version.workspace = true",
            "edition.workspace = true",
            "rust-version.workspace = true",
            "license.workspace = true",
        ] {
            assert!(
                text.contains(required),
                "crates/{name}/Cargo.toml must inherit `{required}`"
            );
        }
        for forbidden in [
            "strata-crypto",
            "\nctor =",
            "\nort =",
            "\nusearch",
            "\nfastembed",
            "version = \"7.1.",
        ] {
            assert!(
                !text.contains(forbidden),
                "crates/{name}/Cargo.toml contains forbidden dependency/literal `{forbidden}`"
            );
        }
    }
    assert_eq!(member_count, 20, "expected exact 20 workspace crates");
}

#[test]
fn retrieval_structural_invariants() {
    let root = repo_root();
    let retrieval_dir = root.join("crates/flash-core/src/retrieval");

    // Zero `.rs` files directly under retrieval/ besides mod.rs.
    let mut root_rs_files: Vec<String> = fs::read_dir(&retrieval_dir)
        .expect("read retrieval/")
        .filter_map(Result::ok)
        .filter(|e| e.path().is_file())
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            Path::new(&name)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("rs"))
                .then_some(name)
        })
        .collect();
    root_rs_files.sort();
    assert_eq!(
        root_rs_files,
        vec!["mod.rs".to_string()],
        "no loose .rs files allowed directly under crates/flash-core/src/retrieval/"
    );

    // Zero-leak input contract: #[serde(deny_unknown_fields)] on TurnLink, Turn, Session, Query.
    let mod_rs = fs::read_to_string(retrieval_dir.join("mod.rs")).expect("read retrieval/mod.rs");
    for struct_name in [
        "pub struct TurnLink",
        "pub struct Turn",
        "pub struct Session",
        "pub struct Query",
    ] {
        let pos = mod_rs
            .find(struct_name)
            .unwrap_or_else(|| panic!("missing `{struct_name}` in retrieval/mod.rs"));
        let header_start = pos.saturating_sub(140);
        let header = mod_rs.get(header_start..pos).unwrap_or("");
        assert!(
            header.contains("deny_unknown_fields"),
            "`{struct_name}` must keep #[serde(deny_unknown_fields)]"
        );
    }

    // Frozen GBDT markers and checksum entrypoint remain intact.
    let at1 = fs::read_to_string(retrieval_dir.join("seating/at1_scorer_q16.rs"))
        .expect("read at1_scorer_q16.rs");
    assert!(
        at1.contains("// === BEGIN FROZEN GBDT WEIGHTS"),
        "at1_scorer_q16.rs missing BEGIN FROZEN GBDT WEIGHTS marker"
    );
    assert!(
        at1.contains("// === END FROZEN GBDT WEIGHTS ==="),
        "at1_scorer_q16.rs missing END FROZEN GBDT WEIGHTS marker"
    );
    assert!(
        at1.contains("pub fn canonical_gbdt_bytes()"),
        "at1_scorer_q16.rs missing canonical_gbdt_bytes()"
    );
}

#[tokio::test]
async fn six_tool_surface_and_append_only_invariants() {
    let dir = tempfile::tempdir().expect("tempdir");
    let storage: Arc<flash_core::Storage> =
        strata_memory::open(dir.path()).expect("open fresh Strata store");
    let cognitive = Arc::new(Mutex::new(CognitiveEngine::new()));
    let server = McpServer::new(Arc::clone(&storage), cognitive);

    // Initialize MCP session.
    let init = server
        .handle_request(JsonRpcRequest {
            jsonrpc: "2.0".into(),
            id: Some(json!(1)),
            method: "initialize".into(),
            params: Some(json!({
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": { "name": "repo-invariants", "version": "0.1.0" }
            })),
        })
        .await
        .expect("initialize response");
    assert!(init.error.is_none(), "initialize failed: {:?}", init.error);

    // 1. tools/list advertises exact 6 canonical tools within the 22 KiB wire budget.
    let list_resp = server
        .handle_request(JsonRpcRequest {
            jsonrpc: "2.0".into(),
            id: Some(json!(2)),
            method: "tools/list".into(),
            params: None,
        })
        .await
        .expect("tools/list response");
    let list_val = list_resp.result.expect("tools/list result");
    let wire_bytes = serde_json::to_vec(&list_val)
        .expect("serialize tools/list")
        .len();
    assert!(
        wire_bytes <= 22_528,
        "tools/list wire size {wire_bytes} exceeds 22 KiB budget"
    );

    let mut names: Vec<String> = list_val
        .get("tools")
        .and_then(Value::as_array)
        .expect("tools array")
        .iter()
        .filter_map(|t| t.get("name").and_then(Value::as_str).map(str::to_string))
        .collect();
    names.sort();
    assert_eq!(
        names,
        vec![
            "causal_walk",
            "curate",
            "precedent",
            "recall",
            "remember",
            "session",
        ],
        "tools/list must expose exact 6 canonical tools"
    );

    // 2. session(action="status", view="tools") strips withheld actions.
    let guide_resp = server
        .handle_request(JsonRpcRequest {
            jsonrpc: "2.0".into(),
            id: Some(json!(3)),
            method: "tools/call".into(),
            params: Some(json!({
                "name": "session",
                "arguments": { "action": "status", "view": "tools" }
            })),
        })
        .await
        .expect("session view=tools response");
    let guide_text = serde_json::to_string(&guide_resp.result).expect("serialize tool guide");
    assert!(
        !guide_text.contains("\"delete_knowledge\""),
        "session(view=tools) must not expose withheld delete_knowledge"
    );

    // 3. Append-only non-erasure: purge/delete return unavailable_in_4_0; suppress hides without shrinking log.
    let save_resp = server
        .handle_request(JsonRpcRequest {
            jsonrpc: "2.0".into(),
            id: Some(json!(4)),
            method: "tools/call".into(),
            params: Some(json!({
                "name": "remember",
                "arguments": {
                    "action": "save",
                    "content": "Append-only invariant probe memory",
                    "tags": ["invariant-probe"]
                }
            })),
        })
        .await
        .expect("remember response");
    let save_result = save_resp.result.expect("remember result");
    let mem_id = save_result
        .get("structuredContent")
        .and_then(|s| s.get("nodeId").or_else(|| s.get("id")))
        .and_then(Value::as_str)
        .expect("saved memory id")
        .to_string();

    for withheld in ["delete", "purge"] {
        let resp = server
            .handle_request(JsonRpcRequest {
                jsonrpc: "2.0".into(),
                id: Some(json!(5)),
                method: "tools/call".into(),
                params: Some(json!({
                    "name": "curate",
                    "arguments": {
                        "action": "memory",
                        "params": { "action": withheld, "id": &mem_id }
                    }
                })),
            })
            .await;
        let text = serde_json::to_string(&resp).expect("serialize withheld response");
        assert!(
            text.contains("unavailable_in_4_0"),
            "curate memory action `{withheld}` must return unavailable_in_4_0, got: {text}"
        );
    }

    let bytes_before = dir_byte_size(&dir.path().join("log"));
    let sup_resp = server
        .handle_request(JsonRpcRequest {
            jsonrpc: "2.0".into(),
            id: Some(json!(6)),
            method: "tools/call".into(),
            params: Some(json!({
                "name": "curate",
                "arguments": {
                    "action": "suppress",
                    "id": &mem_id,
                    "reason": "invariant test"
                }
            })),
        })
        .await
        .expect("suppress response");
    assert!(
        sup_resp.error.is_none(),
        "suppress failed: {:?}",
        sup_resp.error
    );
    let sup_result = sup_resp.result.expect("suppress result");
    assert_ne!(
        sup_result.get("isError").and_then(Value::as_bool),
        Some(true),
        "curate(action=suppress) returned tool error: {sup_result}"
    );
    let bytes_after = dir_byte_size(&dir.path().join("log"));
    assert!(
        bytes_after >= bytes_before,
        "Strata log must be append-only (bytes shrunk from {bytes_before} to {bytes_after})"
    );
    // Verify suppressed memory is actually hidden from exact-handle recall.
    let recall_resp = server
        .handle_request(JsonRpcRequest {
            jsonrpc: "2.0".into(),
            id: Some(json!(7)),
            method: "tools/call".into(),
            params: Some(json!({
                "name": "recall",
                "arguments": { "handle": &mem_id }
            })),
        })
        .await
        .expect("recall after suppress response");
    let recall_text = serde_json::to_string(&recall_resp).expect("serialize recall");
    assert!(
        !recall_text.contains("Append-only invariant probe memory"),
        "suppressed memory must stay hidden from reads: {recall_text}"
    );
}

#[test]
fn agent_prose_surface_stays_minimal() {
    let root = repo_root();
    let agents_md = root.join("AGENTS.md");
    assert!(
        agents_md.is_file(),
        "minimal AGENTS.md must exist at repo root"
    );
    let size = fs::metadata(&agents_md).expect("stat AGENTS.md").len();
    assert!(
        size <= 600,
        "AGENTS.md grew to {size} bytes (exceeds Condition C minimal 600-byte ceiling)"
    );

    let pruned_paths = [
        "CLAUDE.md",
        "GEMINI.md",
        ".cursorrules",
        ".cursor/rules/flash.mdc",
        ".cursor/rules/flash-protocol.mdc",
        "skills",
        "agents/rust-auditor.md",
        "agents/lateral-thinker.md",
        "crates/flash-core/src/retrieval/AGENTS.md",
        "docs/TOOL-CONTRACTS.md",
        "docs/RUST_QUALITY_GATE.md",
        "docs/AGENT-MEMORY-PROTOCOL.md",
        "SKEPTIC_AUDIT.md",
        "EXPERIMENT_LOG.md",
    ];
    for rel in pruned_paths {
        assert!(
            !root.join(rel).exists(),
            "pruned agent-prose path `{rel}` returned; enforce behavior with tests/lints instead"
        );
    }
}

#[test]
fn public_repo_and_brand_hygiene() {
    let root = repo_root();
    let forbidden_brand = [
        "VST-RS-",
        "GOD TIER 2026",
        concat!("root-cause ", "recall@1"),
        concat!("causal bridge ", "recall@1"),
        concat!("Flash ", "60%"),
        concat!("vector search ", "0%"),
        "vestige-mcp-server",
        "dmVzdGlnZS",
        "stara-companion.pages.dev",
    ];
    let stale_repo_refs = [
        "elkaix/flash",
        "elkaix.github.io/flash",
        "io.github.elkaix/flash",
        "ghcr.io/elkaix/",
        "elkaix/proof-carrying-pr-action",
    ];
    let brand_scan_dirs = [
        "crates",
        "packages",
        "hooks",
        "scripts",
        "apps/dashboard/src",
    ];
    let wide_hygiene_dirs = [
        ".github",
        "actions",
        "apps/dashboard/src",
        "assets/templates",
        "benchmarks",
        "crates",
        "docs",
        "hooks",
        "integrations",
        "packages",
        "plugins",
        "scripts",
        "workers",
    ];
    let root_docs = [
        "README.md",
        "AGENTS.md",
        "CONTRIBUTING.md",
        "SECURITY.md",
        "THIRD-PARTY-NOTICES.md",
        "CITATION.cff",
        "Dockerfile.airgap",
        "publiccode.yml",
        "server.json",
        "llms.txt",
        "llms-install.md",
    ];
    let mut violations = Vec::new();
    for rel_file in root_docs {
        let p = root.join(rel_file);
        if let Ok(text) = fs::read_to_string(&p) {
            for needle in forbidden_brand {
                if text.contains(needle) {
                    violations.push(format!("{rel_file}: contains forbidden `{needle}`"));
                }
            }
            for needle in stale_repo_refs {
                if text.contains(needle) {
                    violations.push(format!("{rel_file}: contains stale repo ref `{needle}`"));
                }
            }
            for leak in find_non_placeholder_home_paths(&text) {
                violations.push(format!("{rel_file}: contains local user path `{leak}`"));
            }
        }
    }
    for rel_dir in brand_scan_dirs {
        let dir = root.join(rel_dir);
        if dir.is_dir() {
            visit_files(&dir, &mut |path| {
                if path.ends_with("tests/repo_invariants.rs") {
                    return;
                }
                if !is_text_hygiene_ext(path) {
                    return;
                }
                let Ok(text) = fs::read_to_string(path) else {
                    return;
                };
                let rel = path.strip_prefix(&root).unwrap_or(path);
                for needle in forbidden_brand {
                    if text.contains(needle) {
                        violations
                            .push(format!("{}: contains forbidden `{needle}`", rel.display()));
                    }
                }
            });
        }
    }
    for rel_dir in wide_hygiene_dirs {
        let dir = root.join(rel_dir);
        if dir.is_dir() {
            visit_files(&dir, &mut |path| {
                if path.ends_with("tests/repo_invariants.rs") {
                    return;
                }
                if !is_text_hygiene_ext(path) {
                    return;
                }
                let Ok(text) = fs::read_to_string(path) else {
                    return;
                };
                let rel = path.strip_prefix(&root).unwrap_or(path);
                for needle in stale_repo_refs {
                    if text.contains(needle) {
                        violations.push(format!(
                            "{}: contains stale repo ref `{needle}`",
                            rel.display()
                        ));
                    }
                }
                for leak in find_non_placeholder_home_paths(&text) {
                    violations.push(format!(
                        "{}: contains local user path `{leak}`",
                        rel.display()
                    ));
                }
            });
        }
    }
    if let Ok(codeowners) = fs::read_to_string(root.join(".github/CODEOWNERS"))
        && codeowners.contains("@elkaix")
    {
        violations.push(".github/CODEOWNERS: references stale `@elkaix` owner".to_string());
    }
    assert!(
        violations.is_empty(),
        "public-repo hygiene violations:\n{}",
        violations.join("\n")
    );
}

#[test]
fn non_placeholder_home_path_detector_catches_real_usernames() {
    assert_eq!(
        find_non_placeholder_home_paths("VENV=/Users/realperson/work/venv/bin/python"),
        vec!["/Users/realperson"]
    );
    assert_eq!(
        find_non_placeholder_home_paths("cfg = \"/home/jdoe/.env\""),
        vec!["/home/jdoe"]
    );
    assert!(find_non_placeholder_home_paths("--data-dir /Users/you/projects/app").is_empty());
    assert!(find_non_placeholder_home_paths("re.sub(r\"/Users/[^/]+\", \"x\", s)").is_empty());
    assert!(find_non_placeholder_home_paths("C:/Users/A B/.operator/gate.py").is_empty());
}

fn is_text_hygiene_ext(path: &Path) -> bool {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    matches!(
        ext,
        "rs" | "ts"
            | "js"
            | "cjs"
            | "mjs"
            | "svelte"
            | "py"
            | "sh"
            | "toml"
            | "json"
            | "yaml"
            | "yml"
            | "tf"
            | "md"
            | "txt"
    )
}

fn find_non_placeholder_home_paths(text: &str) -> Vec<String> {
    const ALLOWED_USERS: &[&str] = &[
        "you",
        "dev",
        "alex",
        "samplehome",
        "nobody",
        "example",
        "user",
        "username",
        "other",
        "someone",
        "A B",
    ];
    let mut hits = Vec::new();
    for prefix in ["/Users/", "/home/"] {
        let mut rest = text;
        while let Some(idx) = rest.find(prefix) {
            let after = &rest[idx + prefix.len()..];
            let end = after
                .find([
                    '/', '\\', '"', '\'', '`', ')', ']', '}', ',', ';', ':', '\n', '\r', '\t',
                ])
                .unwrap_or(after.len());
            let raw_seg = after[..end].trim();
            let seg = if raw_seg == "A B" {
                raw_seg
            } else {
                raw_seg.split_whitespace().next().unwrap_or("")
            };
            let is_pattern = seg.is_empty()
                || seg.starts_with(['[', '(', '<', '{', '$', '*', '.', '^', '?', '%']);
            if !is_pattern && !ALLOWED_USERS.contains(&seg) {
                hits.push(format!("{prefix}{seg}"));
            }
            rest = after;
        }
    }
    hits
}

fn dir_byte_size(dir: &Path) -> u64 {
    let mut total = 0u64;
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file() {
                total = total.saturating_add(entry.metadata().map_or(0, |m| m.len()));
            } else if p.is_dir() {
                total = total.saturating_add(dir_byte_size(&p));
            }
        }
    }
    total
}

fn visit_files(dir: &Path, f: &mut impl FnMut(&Path)) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        if matches!(
            name.to_str(),
            Some("target" | "node_modules" | "build" | ".svelte-kit" | "__pycache__")
        ) {
            continue;
        }
        if path.is_dir() {
            visit_files(&path, f);
        } else if path.is_file() {
            f(&path);
        }
    }
}
