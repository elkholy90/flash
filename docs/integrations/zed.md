# Using Flash with Zed

Flash connects to Zed as a local MCP `context_servers` provider so Zed's AI assistant remembers exact repository decisions, walks regressions backward with `causal_walk`, and logs actions in a local BLAKE3 audit trail at `$0.00` API cost.

## Configure Zed `settings.json`

Open Zed settings (`~/.config/zed/settings.json`) and add:

```json
{
  "context_servers": {
    "flash": {
      "command": {
        "path": "npx",
        "args": ["-y", "flash-mcp-server"]
      }
    }
  }
}
```

## Native Rust binary option

Install the standalone Rust binary via Homebrew:

```bash
brew install elkholy90/flash
```

Then point Zed directly to `flash-mcp`:

```json
{
  "context_servers": {
    "flash": {
      "command": {
        "path": "flash-mcp",
        "args": []
      }
    }
  }
}
```

## Verify

Open the Zed Assistant panel and call `session(action="start")` on the `flash` context server.
