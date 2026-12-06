# Flash MCP Server

The Causal Proof Engine and operating system for AI agents. Strata, a signed append-only log, is the kernel: zero vectors, zero RAG, and every answer carries its proof.

This crate provides the `flash-mcp` stdio MCP server plus the `flash` CLI.
The cognitive engine lives in `flash-core`; this crate owns protocol handling,
tool dispatch, optional dashboard serving, backups, restore, update, and
portable import/export commands.

## Install

For normal users, download the v3.1.1 archive from the GitHub Release. Do not install this version with npm.

For local development:

```bash
cargo build --release -p flash-mcp
```

## Register With An MCP Client

Use the command `flash-mcp` in any stdio MCP client:

```json
{
  "mcpServers": {
    "flash": {
      "command": "flash-mcp"
    }
  }
}
```

Examples:

```bash
claude mcp add flash flash-mcp -s user
codex mcp add flash -- flash-mcp
```

## Transports

- Default: JSON-RPC 2.0 over stdio.
- Optional: MCP-over-HTTP on `/mcp`, enabled only with `--http`,
  `--http-port`, or `FLASH_HTTP_ENABLED=1`.
- Dashboard: `flash dashboard` or `FLASH_DASHBOARD_ENABLED=1`.

HTTP and dashboard bearer tokens are generated locally; see
[`docs/CONFIGURATION.md`](../../docs/CONFIGURATION.md).

## Current Tool Surface

The server exposes the current unified MCP tools from
[`src/server.rs`](src/server.rs), including:

- `session`, `remember`, `recall`, `causal_walk`, `curate`, `precedent`

Inspect `tools/list` or call `session(action="status", view="tools")` for live action schemas.
For receipt semantics, replay boundaries, and durability guarantees, see
[`docs/DECISION_RECEIPTS.md`](../../docs/DECISION_RECEIPTS.md) and the root
[`README.md`](../../README.md).

## License

MIT
