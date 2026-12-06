# Flash Claude Code plugin

One install loads the Flash MCP server, the Reflex hook fragments from `hooks/settings.*.fragment.json`, and the Operator Lite pre-tool gate.

```text
/plugin install flash@flash
```

The same line from a shell:

```bash
claude plugin install flash@flash
```

Add the marketplace once if it is not already known:

```bash
claude plugin marketplace add elkholy90/flash
```

## Team rollout

Commit this in the repository's `.claude/settings.json`. After a collaborator trusts the folder, Claude Code registers the marketplace and prompts them to install the plugin:

```json
{
  "extraKnownMarketplaces": {
    "flash": {
      "source": {
        "source": "github",
        "repo": "elkholy90/flash"
      }
    }
  },
  "enabledPlugins": {
    "flash@flash": true
  }
}
```

This repository commits that file. `enabledPlugins` turns the plugin on for the project. A `github` marketplace still needs one `claude plugin install flash@flash --scope project` per clone. Hooks register on the next session, or when the session runs `/reload-plugins`.

## What the plugin starts

- MCP server `flash` (`plugin:flash:flash` in `/mcp`). `bin/flash-mcp.js` runs `flash-mcp` when it is already on `PATH`. Otherwise it runs `npx -y flash-mcp-server@<plugin version>`. npm `flash-mcp-server` latest is still 5.0.1; the plugin version is 6.2.2, so the npx fallback works after that release is published. Until then, put the 6.2.2 `flash-mcp` binary on `PATH`.
- Hook fragments, copied byte-for-byte from `hooks/`: rules (`SessionStart`), stop-memory, preflight, and Sanhedrin. The empty `settings.fragment.json` is bundled and not loaded.
- Operator Lite on `PreToolUse`. The hook runs `~/.operator/gate/operator-gate.py hook --source claude` when that file exists, and exits 0 when it does not, so a machine that has not run `npx @flash/init --guard` is not blocked. Install the gate with `npx @flash/init --guard` from an owner terminal.
