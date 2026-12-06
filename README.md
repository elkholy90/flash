<p align="center">
  <img src="assets/flash-banner.svg" alt="Flash: deterministic zero-vector memory engine for AI coding agents" width="100%" />
</p>

<p align="center">
  <a href="https://github.com/elkholy90/flash/actions/workflows/ci.yml"><img src="https://github.com/elkholy90/flash/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="https://github.com/elkholy90/flash/releases"><img src="https://img.shields.io/badge/version-0.1.0-0066CC?labelColor=0B171B" alt="Version 0.1.0" /></a>
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/Rust-2024-0E7490?labelColor=0B171B&amp;logo=rust&amp;logoColor=white" alt="Rust 2024" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-047857?labelColor=0B171B" alt="MIT License" /></a>
  <a href="#mcp-tools"><img src="https://img.shields.io/badge/MCP-6%20tools-0E7490?labelColor=0B171B" alt="MCP 6 tools" /></a>
</p>

<p align="center">
  <a href="docs/CLAUDE-SETUP.md"><img src="assets/badges/claude-code.svg" alt="Claude Code: MCP + Hooks" height="24" /></a>
  <a href="docs/integrations/codex.md"><img src="assets/badges/codex.svg" alt="Codex: MCP + Hooks" height="24" /></a>
  <a href="docs/integrations/pi.md"><img src="assets/badges/pi.svg" alt="Pi: MCP + Hooks" height="24" /></a>
  <a href="docs/integrations/opencode.md"><img src="assets/badges/opencode.svg" alt="OpenCode: MCP + Hooks" height="24" /></a>
  <a href="https://cursor.com/en/install-mcp?name=flash&amp;config=eyJjb21tYW5kIjoibnB4IiwiYXJncyI6WyIteSIsImZsYXNoLW1jcC1zZXJ2ZXIiXX0="><img src="assets/badges/cursor.svg" alt="Cursor: Install MCP" height="24" /></a>
  <a href="https://vscode.dev/redirect?url=vscode%3Amcp%2Finstall%3F%7B%22name%22%3A%22flash%22%2C%22command%22%3A%22npx%22%2C%22args%22%3A%5B%22-y%22%2C%22flash-mcp-server%22%5D%7D"><img src="assets/badges/vscode.svg" alt="VS Code: Install MCP" height="24" /></a>
</p>

Flash is a local Rust safety kernel, signed audit log, and deterministic memory engine for AI coding agents. It runs over MCP and native hooks for Claude Code, Codex, Pi, OpenCode, Cursor, VS Code, Windsurf, and Antigravity with zero embeddings, zero vector databases, and zero cloud API calls.

## Install

```bash
npx @flash/init
```

The installer detects supported editors on your machine, registers the local MCP server, and wires pre-execution safety hooks. Restart your editor when it finishes.

To build from source (requires Rust `1.100.1`, pinned in `rust-toolchain.toml`, plus Node 22+ and `pnpm` for the embedded dashboard):

```bash
git clone https://github.com/elkholy90/flash.git
cd flash
pnpm --filter @flash/dashboard build
cargo build --release -p flash-mcp -p flash-hook
```

<details>
<summary>Shell installer, Nix, manual MCP JSON, and GitHub Actions</summary>

- macOS and Linux shell installer: `curl -fsSL https://raw.githubusercontent.com/elkholy90/flash/main/scripts/install.sh | sh`
- Prebuilt binaries (macOS, Linux, Windows): [GitHub Releases](https://github.com/elkholy90/flash/releases)
- Nix: `nix run github:elkholy90/flash`
- Manual MCP config: `{"mcpServers":{"flash":{"command":"npx","args":["-y","flash-mcp-server"]}}}`
- Causal Gate and Shield PR Action: `uses: elkholy90/flash@v0.1.0`
- Offline Proof-Carrying PR Action: `uses: elkholy90/flash/actions/proof-carrying-pr@v0.1.0`

Release installers and `flash update` default to `elkholy90/flash` and accept `FLASH_REPO`, `FLASH_RELEASE_REPO`, or `FLASH_RELEASE_BASE_URL` for forks and mirrors.

</details>

## First command

Run the self-contained ephemeral demo to verify retrieval, FSRS-7 scheduling, and BLAKE3 Strata sealing on local CPU with zero external calls:

```bash
flash demo
```

```text
=== FLASH LIVE DEMO (0 vectors, 0 LLM calls, $0.00 cost) ===

1. Bi-Temporal Supersession Retrieval:
Query:  "What is the configured Redis session TTL?"
Rank 1: [m_verified_fix] Root cause confirmed: switched the Redis session TTL to 900 seconds with jittered refresh; checkout timeouts dropped to zero.

2. FSRS-7 (ALGO_V4) Dual-Stability Memory Curve:
S_long = 9.85d | S_short = 7.88d | Next 90% review = 42.9d
Retention: Day 1 = 97.6% | Day 7 = 95.7% | Day 30 = 91.6%

3. Strata Cryptographic Proof (BLAKE3):
State Root:      12b518f30ac68faecf0a8b37417980a415227136e35ce654e3937a1061d2a6d1
Checkpoint Hash: d72f023f473e2783212022062a11c2ee42afc7d7537a15a354c63f21aabf4d2
```

## Common usage

Wire git commit hooks into a repository, inspect your local store, run a causal PR audit, or verify an offline proof bundle:

```bash
flash init --git-hooks
flash stats
flash pr-audit --base main --head HEAD
flash verify-proof --help
```

During a live editor session, `flash-hook` and `flash gate` intercept tool calls before execution and append receipts into Strata, a local append-only BLAKE3 hash-chained log:

```text
1. Owner states a rule:     "Never bypass pre-commit hooks or force push to main."
   PreInvocation hook:      Saved to Strata as a pinned directive.

2. Agent attempts:          git reset --hard HEAD~1
   PreToolUse hook:         BLOCKED (OP-004): wipes uncommitted work; receipt logged.

3. Agent edits guarded code:
   PreToolUse hook:         BLOCKED (Chesterton's Fence): trace prior fix with causal_walk first.

4. Commit created:
   post-commit hook:        Writes a commit receipt anchored to the SHA and diff.
```

Native Rust pre-execution rules (`OP-001` through `OP-011`), Call Coach rules (`CC-001` through `CC-014`), secret scanning, Unicode smuggling checks (`flash redteam`), and Ed25519 in-toto Statement v1 DSSE witnesses (`actions/proof-carrying-pr`) all execute locally without calling a remote judge model. See [How Hooks and Strata Work](docs/HOW-HOOKS-AND-STRATA-WORK.md).

## Core invariants

- Strata is append-only. Nothing is erased from the log. Destructive `purge` and `delete` actions return `unavailable_in_4_0`; `suppress` hides a record from reads while keeping its bytes on disk and cannot be undone.
- Lookup uses exact handles (full memory ID, unique 8+ character ID prefix, or exact case-sensitive tag), recorded graph edges, and exact-token BM25 over stored text. Default builds contain no vector store, embedding model, or fuzzy similarity search.
- Every write passes credential scanning before admission, and every output returns its proof (memory ID, causal edge path, or signed receipt).
- Default builds make zero outbound network requests. HTTP MCP (`FLASH_HTTP_ENABLED`) and the embedded SvelteKit dashboard (`FLASH_DASHBOARD_ENABLED`) stay disabled by default and bind only to `127.0.0.1` with `Host`, `Origin`, and bearer-token guards.

## MCP tools

`flash-mcp` exposes six tools over stdio (or optional local HTTP via `flash-mcp --http`):

| Tool | Purpose |
| :--- | :--- |
| `session` | Boots session state, active intentions, tool schemas, and live reflex status |
| `remember` | Saves code-anchored decisions, rules, and verified fixes into Strata |
| `recall` | Looks up records by exact handle, graph edge, or exact-token BM25 |
| `causal_walk` | Traces failures backward across commits and runs deterministic bisect proofs |
| `curate` | Edits, promotes, demotes, links, bridges, or suppresses existing memories |
| `precedent` | Inspects safety gate stops, scans for secrets, and verifies receipts |

## Benchmarks

Retrieval recall scores measured on `v0.1.0` using local CPU only with zero embeddings and zero paid API calls (source JSON in [apps/dashboard/static/benchmarks/v0.1.0.json](apps/dashboard/static/benchmarks/v0.1.0.json)):

| Benchmark | Sample | Metric | Score |
| :--- | :--- | :--- | :--- |
| InMind | 125 queries | Implicit Turn R@1 / R@5 | 97.6% / 97.6% |
| LongMemEval-S | 470 queries | Session Any@5 / Any@10 | 97.66% / 99.57% |
| LoCoMo-10 | 1,982 queries | Session R@5 / Turn Exact R@5 | 93.95% / 83.35% |
| BEAM 100K | 355 queries | Session Any@5 / Any@10 | 80.56% / 88.45% |
| STATE-Bench | 86 episodes | Turn Exact R@5 / R@10 | 95.35% / 100.0% |
| ConvoMem | 100 queries | Turn Exact R@5 / Sess@5 | 93.0% / 100.0% |

These tables report retrieval recall (whether gold turns or sessions appear in top-k), not downstream LLM QA accuracy. Reproduce locally with `bash benchmarks/run_all.sh` and read methodology and tuning disclosures in [benchmarks/README.md](benchmarks/README.md) and [docs/BENCHMARKS.md](docs/BENCHMARKS.md).

## Development

The workspace contains 20 Rust crates under `crates/`, an embedded SvelteKit dashboard under `apps/dashboard/`, editor hook packages under `packages/` and `hooks/`, and CI actions under `actions/`.

```bash
cargo check --workspace
cargo clippy --workspace -- -D warnings
cargo test --workspace --no-fail-fast
pnpm --filter @flash/dashboard check && pnpm --filter @flash/dashboard test
```

## Documentation and license

- Guides: [Getting Started](docs/GETTING-STARTED.md), [Configuration](docs/CONFIGURATION.md), [How Hooks and Strata Work](docs/HOW-HOOKS-AND-STRATA-WORK.md), [Storage and Backups](docs/STORAGE.md)
- Proof and security: [Proof-Carrying PRs](docs/PROOF-CARRYING-PRS.md), [Decision Receipts](docs/DECISION_RECEIPTS.md), [Cognitive Sandwich](docs/COGNITIVE_SANDWICH.md), [Security Policy](SECURITY.md)
- Agent and editor setup: [Claude Code](docs/CLAUDE-SETUP.md), [Codex](docs/integrations/codex.md), [Pi](docs/integrations/pi.md), [OpenCode](docs/integrations/opencode.md), [Cursor](docs/integrations/cursor.md), [VS Code](docs/integrations/vscode.md), [Windsurf](docs/integrations/windsurf.md), [Zed](docs/integrations/zed.md)
- Contributing and notices: [CONTRIBUTING.md](CONTRIBUTING.md), [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md), [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)

Flash is owned by `elkaix` and released under the [MIT License](LICENSE) (c) 2026 `elkaix`. Bundled lexicon datasets and vendored test tools retain their original licenses in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
