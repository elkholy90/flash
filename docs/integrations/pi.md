# Pi

Connect Flash to [Pi](https://github.com/mariozechner/pi-coding-agent) (`pi`) for local pre-execution safety hooks, BLAKE3 decision receipts, and zero-vector cross-session memory.

## Prerequisites

- **Pi CLI** (`pi`) installed
- **Flash binaries** (`flash-mcp`, `flash`, `flash-hook`) installed via `npx @flash/init` or built from source (`cargo build --release -p flash-mcp -p flash-hook`)

## Automatic Setup

```bash
npx @flash/init --client pi
```

Or install only the Pi hook extension:

```bash
node hooks/runtimes/install.js --runtime pi --guard
```

## Manual MCP Setup

### 1. Register the Flash MCP server

```bash
pi mcp add flash -- "$(which flash-mcp)"
```

Use `-l` to write `.pi/mcp.json` in the current project instead of `~/.pi/agent/mcp.json`:

```bash
pi mcp add flash -l -- "$(which flash-mcp)"
```

Equivalent `~/.pi/agent/mcp.json` entry:

```json
{
  "mcpServers": {
    "flash": {
      "command": "npx",
      "args": ["-y", "flash-mcp-server"]
    }
  }
}
```

### 2. Verify

```bash
pi mcp list
```

Confirm `flash` appears with its six tools: `session`, `remember`, `recall`, `causal_walk`, `curate`, and `precedent`.

## Hook Extension

Installing the `pi` runtime copies `hooks/runtimes/pi/index.js` into `~/.pi/agent/extensions/flash/index.js` (or `<repo>/.pi/extensions/flash/index.js` with `--project <dir>`).

Events wired through `flash-bridge.cjs --runtime pi`:

| Pi Event | Flash Hook | Role |
| :--- | :--- | :--- |
| `session_start` | `SessionStart` | Loads pinned directives and session capsule |
| `before_agent_start` | `UserPromptSubmit` | Injects exact-handle / BM25 recall context |
| `tool_call` | `PreToolUse` | Enforces deterministic safety rules and returns `{ block: true, reason }` on deny |
| `tool_result` | `PostToolUse` / `PostToolUseFailure` | Records failure pairings and commit receipts |
| `session_before_compact` | `PreCompact` | Flushes memory state before compaction |
| `agent_settled` | `Stop` | Verifies turn receipts |
