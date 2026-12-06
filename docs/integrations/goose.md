# Using Flash with Block Goose

Flash plugs into Block Goose as a native local MCP extension that remembers exact architecture decisions, traces failing tests backward to commits, and records a tamper-evident BLAKE3 audit log at `$0.00` runtime API cost.

## Setup via Goose CLI

Run `goose configure`, select **Add Extension**, choose **Command-line Extension**, and enter:

- **Name:** `flash`
- **Command:** `npx -y flash-mcp-server`

## Setup via `~/.config/goose/config.yaml`

```yaml
extensions:
  flash:
    name: Flash
    type: stdio
    cmd: npx
    args:
      - "-y"
      - "flash-mcp-server"
    enabled: true
```

## Native Rust binary option

Install via Homebrew to skip Node startup completely:

```bash
brew install elkholy90/flash
```

Set `cmd: flash-mcp` and `args: []` in `~/.config/goose/config.yaml`.

## Verify

Ask Goose to call `session(action="start")` on the `flash` extension and confirm it returns your local Strata context.
