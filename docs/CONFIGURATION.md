# Configuration Reference

> Environment variables, CLI commands, and setup options for Flash `0.1.0`

---

## Offline by default

A default build has no embedding model, so there is **no first-run download**, and it
makes no startup version check. Nothing is fetched when it starts. The calls that can
use the network are all explicit:

| Call | Network use | In a release build |
|------|-------------|--------------------|
| `flash update` | Downloads a release archive and its `.sha256` from GitHub, verifies the checksum, replaces the binaries | Yes, only when you run it |
| `flash backup` | Creates an owner-only, Ed25519-sealed segment backup on local disk | No network |
| `causal_walk(action="prove")` | Runs deterministic local bisect and generates cryptographic proof cards | No network |

The dashboard listens on `127.0.0.1` only. The optional HTTP transport binds `127.0.0.1`
unless you set `FLASH_HTTP_BIND`.

---

## Environment Variables

These are read by the default `0.1.0` build:

| Variable | Default | Description |
|----------|---------|-------------|
| `FLASH_DATA_DIR` | OS per-user data directory | Data directory fallback; overridden by `--data-dir`. The Strata log lives in `<dir>/log/` |
| `RUST_LOG` | `info` | Log verbosity and per-module filtering. Logs go to stderr, because stdout carries the protocol |
| `FLASH_DASHBOARD_PORT` | `3927` | Dashboard HTTP and WebSocket port. `flash dashboard --port` sets it for one run |
| `FLASH_DASHBOARD_ENABLED` | `false` | Set `true` or `1` to have `flash-mcp` serve the web dashboard for as long as it runs |
| `FLASH_HTTP_ENABLED` | `false` | Set `true` or `1` to enable the optional MCP-over-HTTP transport. `--http` does the same |
| `FLASH_HTTP_PORT` | `3928` | MCP-over-HTTP port. `--http-port` also enables HTTP |
| `FLASH_HTTP_BIND` | `127.0.0.1` | HTTP bind address |
| `FLASH_HTTP_ALLOWED_ORIGINS` | localhost origins for the HTTP port | Comma-separated browser origins allowed to call MCP-over-HTTP |
| `FLASH_AUTH_TOKEN` | auto-generated | Bearer token for the HTTP transport |
| `FLASH_STATE_TTL_DAYS` | `30` | Lifetime of a `state` record when you give no `validUntil`. `0` disables the default |

---

## CLI Commands

In v6.2, the host-boundary commands manage the process lifecycle, while analysis and
verification commands automatically route over `~/.flash/reflex.sock` when `flash-mcp`
is active to eliminate `.serve.lock` collisions.

### Host-Boundary Commands

```bash
flash serve                         # Starts flash-mcp and binds reflex.sock
flash reflex <event>                # Sub-millisecond reflex hook client
flash backup <new-folder>           # Owner-only Ed25519 segment sealed copy
flash update                        # Updates Flash binaries from latest GitHub release
flash dashboard                     # Serves http://127.0.0.1:3927
```

### Zero-Lock IPC & Verification Commands

```bash
flash stats                         # Counts, due for review, average retention
flash health                        # Health check with warnings and recommendations
flash prove --logged-write <id> --repo <dir> --good <ref> --bad <ref> --test '<cmd>'
                                      # Deterministic bisect and signed cryptographic proof card
flash strata-verify <data-dir>      # Live BLAKE3 & Ed25519 segment cryptographic verification
flash scan-secrets                  # Audit the log and workspace for credential leaks
flash connect --dry-run             # Join memories recording the exact same byte identities
flash project --repo <dir>          # Lock-free CLAUDE.md / AGENTS.md rule fence compilation
flash selftest                      # Self-test verification suite
```

---

## Client Configuration

### Claude Code

```bash
claude mcp add flash flash-mcp -s user
```

### Cursor

Add to `~/.cursor/mcp.json`:
```json
{
  "mcpServers": {
    "flash": {
      "command": "flash-mcp"
    }
  }
}
```

### VS Code (Copilot)

Add to `.vscode/mcp.json` or user settings:
```json
{
  "servers": {
    "flash": {
      "command": "flash-mcp"
    }
  }
}
```

### OpenCode

Add to `opencode.json`:
```json
{
  "$schema": "https://opencode.ai/config.json",
  "mcp": {
    "flash": {
      "type": "local",
      "command": ["flash-mcp"],
      "enabled": true,
      "timeout": 10000
    }
  }
}
```
