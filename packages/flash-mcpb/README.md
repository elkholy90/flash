# Flash MCPB

One-click installation bundle for Claude Desktop.

## For Users

1. Download `flash-5.0.0.mcpb` from GitHub Releases
2. Double-click to install
3. Restart Claude Desktop

That's it. No npm, no terminal, no config files.

## For Developers

### Building the bundle

```bash
# Install mcpb CLI
npm install -g @anthropic-ai/mcpb

# Download binaries from GitHub release
./build.sh

# Pack
mcpb pack
```

### Structure

```
flash-mcpb/
├── manifest.json        # Bundle metadata
├── server/              # Platform binaries (downloaded)
│   ├── flash-mcp-darwin-arm64
│   ├── flash-mcp-linux-x64
│   └── flash-mcp-win32-x64.exe
└── flash-5.0.0.mcpb  # Final bundle (generated)
```
