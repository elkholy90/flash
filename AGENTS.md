# Flash

- Verify changes with `cargo clippy --workspace -- -D warnings`, `cargo test --workspace`, and `pnpm --filter @flash/dashboard check && pnpm --filter @flash/dashboard test`.
- Keep local-first behavior (heavy models and verifier hooks remain optional).
- Never describe `suppress` as erasure/deletion, and never introduce vector/fuzzy similarity into engine logic.
