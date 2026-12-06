## AI Agent & Instruction-File Security Scope

Prompt-injection payloads concealed inside `AGENTS.md`, `CLAUDE.md`, `.cursorrules`, `.cursor/rules/`, or pull request diffs (including invisible Unicode TAG characters, Trojan Source bidirectional overrides, and unauthorized Biba control-plane workflow edits) are explicitly in scope for security reports.

This repository enforces deterministic pre-merge inspection using Flash Shield (`flash shield --sarif --fail-on-finding`) and `merge=flash-guard`. To reproduce or verify a report locally without cloud access, run `flash redteam` and `flash doctor --context-rot`.
