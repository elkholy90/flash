# Flash Hooks — Pi

One-command install across OSes:

```sh
node hooks/runtimes/install.js --runtime pi
# Optional: fail-closed pre-execution safety guard
node hooks/runtimes/install.js --runtime pi --guard
```

- **Config / Adapter File**: `index.js`
- **User / Global Path**: `~/.pi/agent/extensions/flash/index.js`
- **Project / Repo Path**: `<repo>/.pi/extensions/flash/index.js`
- **Events Wired**: `session_start`, `before_agent_start`, `tool_call`, `tool_result`, `session_before_compact`, `agent_settled`
- **MCP Registration**:
  ```sh
  pi mcp add flash -- "$(which flash-mcp)"
  ```
- **Activation Note**: Pi auto-loads extensions from `~/.pi/agent/extensions/` and `.pi/extensions/`, or pass `-e ~/.pi/agent/extensions/flash/index.js`.
