# Install Flash

> Autonomous installation instructions for AI coding agents including Claude Code, Cursor, Cline, Kilo Code, OpenCode, Block Goose, Windsurf, Zed, Codex CLI, and Antigravity.

## Why Flash is different

Most AI memory plugins only store summaries in a vector database and still let coding agents wipe your repository or leak secrets. Most security scanners only check static config files and forget every architecture decision when your chat resets.

Flash combines both in one local Rust binary at `$0.00` runtime API cost:

1. **Blocks destructive commands before they run:** Native Rust pre-execution rules (`OP-001` through `OP-011`) and Call Coach checks (`CC-001` through `CC-014`) stop `git reset --hard`, `git clean -fdx`, `rm -rf`, secret leaks, concealed Unicode, and `|| true` test masking locally.
2. **Remembers exact rules and decisions without vectors or cloud keys:** Stores your standing rules, file paths, and commit receipts in an append-only BLAKE3 ledger called Strata on your own machine.
3. **Proves what broke and what passed:** Walks failures backward to the exact commit via `causal_walk` and signs passing local test runs as offline Ed25519 `in-toto` DSSE Proof-Carrying PRs.

## Autonomous installation steps

Execute the matching steps below and run the final verification check.

- [ ] **Step 1: Choose the fastest install method for the user's operating system**
  - Universal automatic installer for Claude Code, Cursor, Windsurf, Codex CLI, and Antigravity:
    ```bash
    npx @flash/init
    ```
  - macOS and Linux via shell script:
    ```bash
    curl -fsSL https://raw.githubusercontent.com/elkholy90/flash/main/scripts/install.sh | sh
    ```
  - Windows prebuilt binaries: download `flash-mcp-x86_64-pc-windows-msvc.zip` from `https://github.com/elkholy90/flash/releases/latest` and place `flash-mcp.exe`, `flash.exe`, and `flash-hook.exe` on `PATH`.
  - From source (requires Rust 1.100.1+):
    ```bash
    git clone https://github.com/elkholy90/flash.git && cd flash && cargo build --release -p flash-mcp -p flash-hook
    ```

- [ ] **Step 2: Configure the MCP server for the active editor or agent**

  **Claude Code, Cursor, Cline, Kilo Code, Windsurf, Antigravity:**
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

  **OpenCode (`opencode.json` or `~/.config/opencode/opencode.json`):**
  ```json
  {
    "mcp": {
      "flash": {
        "type": "local",
        "command": ["npx", "-y", "flash-mcp-server"],
        "enabled": true
      }
    }
  }
  ```

  **Block Goose (`~/.config/goose/config.yaml`):**
  ```yaml
  extensions:
    flash:
      name: Flash
      type: stdio
      cmd: npx
      args: ["-y", "flash-mcp-server"]
      enabled: true
  ```

  **Zed (`settings.json`):**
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

- [ ] **Step 3: Verify installation**
  1. Restart the editor or reload MCP servers.
  2. Call `session(action="start")` on the `flash` MCP server.
  3. Confirm the response returns `action: "start"` and a local Strata verification footer.

## Next references

- Repository and documentation: `https://github.com/elkholy90/flash`
- How Hooks and Strata Work: `https://github.com/elkholy90/flash/blob/main/docs/HOW-HOOKS-AND-STRATA-WORK.md`
- Proof-Carrying PRs: `https://github.com/elkholy90/flash/blob/main/docs/PROOF-CARRYING-PRS.md`
- OWASP Agentic Top 10 mapping: `https://github.com/elkholy90/flash/blob/main/docs/OWASP-AGENTIC-TOP-10.md`
