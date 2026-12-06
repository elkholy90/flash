# Using Flash with Cline and Kilo Code

Flash gives Cline and Kilo Code exact code-anchored cross-session memory, root-cause tracing with `causal_walk`, and local secret scanning without paying for embeddings or sending source code to a cloud API.

## Autonomous install

Paste the raw URL of [llms-install.md](../../llms-install.md) into Cline or Kilo Code and ask it to install Flash:

```text
https://raw.githubusercontent.com/elkholy90/flash/main/llms-install.md
```

## Manual MCP configuration

Add Flash to your Cline or Kilo Code `cline_mcp_settings.json`:

```json
{
  "mcpServers": {
    "flash": {
      "command": "npx",
      "args": ["-y", "flash-mcp-server"],
      "disabled": false,
      "autoApprove": ["session", "recall", "causal_walk", "precedent"]
    }
  }
}
```

## Install reusable agent skills

```bash
npx skills add elkholy90/flash
```

## Verify

Reload MCP servers in Cline or Kilo Code and call `session(action="start")` to confirm Flash boots with a local Strata receipt.
