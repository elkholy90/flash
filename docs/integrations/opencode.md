# OpenCode

> Written for Flash 4.x.

> Give OpenCode a local record of your decisions across TUI, CLI, and desktop sessions.

OpenCode supports local MCP servers through its `mcp` config. Add Flash once and your OpenCode agents can reload project decisions, architecture context, preferences, and previous fixes between sessions.

Verified with OpenCode `1.16.2` on June 8, 2026.

---

## Why OpenCode Users Add Flash

OpenCode is strong at driving real coding work from the terminal. The painful gap is continuity: the next session often has to rediscover what the previous session already learned. Flash gives OpenCode a local, signed log through MCP, so the agent can reuse the project context that should not be trapped in one chat transcript.

Useful records include:

- project decisions: "we use Axum handlers thinly and keep database logic in storage modules"
- preferences: "prefer small focused PRs and explicit verification receipts"
- architecture context: "the dashboard talks to the MCP server through the Axum backend and WebSocket events"
- bug fixes: "OpenCode rejects `mcpServers`; use top-level `mcp.flash` with a command array"
- workflow state: "PR #67 was merged, but the config shape needed correction before promotion"

Flash is local-first. Records are stored in a Strata log on your machine, can be scoped globally or per project, and are found by exact handle (an id or an exact tag) with tools like `flash_session_start`, `flash_recall`, and `flash_smart_ingest`.

---

## Setup

### 1. Install Flash

Install Flash as described in the [README](../../README.md#install) and put `flash-mcp` on your PATH.

Verify the binary:

```bash
flash-mcp --version
```

Point OpenCode at the unpacked binary:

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

### 2. Add Flash To OpenCode

For global use across projects, create or edit:

```bash
mkdir -p ~/.config/opencode
${EDITOR:-vi} ~/.config/opencode/opencode.json
```

Add:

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

OpenCode also supports project-local config. Put the same block in `opencode.json` at the repo root when you want the setting checked in with a project.

For a custom config file, set `OPENCODE_CONFIG=/path/to/opencode.json` before launching OpenCode.

### 3. Verify

Restart OpenCode, then validate the resolved config and MCP server list:

```bash
opencode debug config
opencode mcp list
```

You should see `flash` listed. In a session, ask:

> "What MCP tools can you use?"

Flash tools should be available with the `flash_` prefix, such as `flash_recall`, `flash_smart_ingest`, and `flash_session_start`.

---

## First Use

In OpenCode:

> "Remember that this project uses Rust with Axum and SQLite. Tag it `stack`."

Start a new OpenCode session, then ask:

> "Recall the `stack` tag from Flash."

It comes back, with its memory id. Flash 4.x finds a record by an exact handle (its id or an exact tag), not by resemblance, so name the tag when you save and when you ask. See [Getting Started](../GETTING-STARTED.md#2-the-one-rule-you-find-a-memory-by-its-handle).

---

## Project-Specific Data Directory

To keep a separate store per repo, add `--data-dir` to OpenCode's command array:

```json
{
  "$schema": "https://opencode.ai/config.json",
  "mcp": {
    "flash": {
      "type": "local",
      "command": ["flash-mcp", "--data-dir", "./.flash"],
      "enabled": true,
      "timeout": 10000
    }
  }
}
```

For an absolute path:

```json
{
  "$schema": "https://opencode.ai/config.json",
  "mcp": {
    "flash": {
      "type": "local",
      "command": ["<absolute path from which flash-mcp>", "--data-dir", "/Users/you/projects/my-app/.flash"],
      "enabled": true,
      "timeout": 10000
    }
  }
}
```

---

## Automatic Setup

If `opencode` is installed or `~/.config/opencode` exists, Flash's installer can add the global config automatically:

```bash
curl -fsSL https://raw.githubusercontent.com/elkholy90/flash/main/scripts/setup.sh | sh
```

The installer writes a backup before modifying an existing config file. It also migrates Flash entries copied from older `mcpServers` examples into OpenCode's current `mcp.flash` shape.

---

## Troubleshooting

<details>
<summary>Flash tools do not appear</summary>

1. Verify OpenCode can see configured MCP servers:
   ```bash
   opencode debug config
   opencode mcp list
   ```
2. Verify the binary is on your path:
   ```bash
   which flash-mcp
   ```
3. Use an absolute binary path if OpenCode cannot resolve `flash-mcp`.
4. Restart OpenCode after changing `opencode.json`.
5. Keep `timeout` at `10000` or higher for installed binaries.
</details>

<details>
<summary>Config does not validate</summary>

OpenCode uses the top-level `mcp` key. Do not use the `mcpServers` shape from Claude Desktop, Cursor, or Windsurf.

If you copied an older Flash example that used `mcpServers`, rerun:

```bash
curl -fsSL https://raw.githubusercontent.com/elkholy90/flash/main/scripts/setup.sh | sh
```

Correct:

```json
{
  "mcp": {
    "flash": {
      "type": "local",
      "command": ["flash-mcp"],
      "timeout": 10000
    }
  }
}
```
</details>

<details>
<summary>Too many MCP tools in context</summary>

OpenCode loads MCP tools alongside built-in tools. If you have many MCP servers enabled, disable unused servers or restrict MCP tools per agent in your OpenCode config.
</details>

---

## Also Works With

| IDE | Guide |
|-----|-------|
| Codex | [Setup](./codex.md) |
| Cursor | [Setup](./cursor.md) |
| VS Code (Copilot) | [Setup](./vscode.md) |
| JetBrains | [Setup](./jetbrains.md) |
| Windsurf | [Setup](./windsurf.md) |
| Xcode 26.3 | [Setup](./xcode.md) |
| Claude Code | [Setup](../CONFIGURATION.md#claude-code-one-liner) |
| Claude Desktop | [Setup](../CONFIGURATION.md#claude-desktop-macos) |
