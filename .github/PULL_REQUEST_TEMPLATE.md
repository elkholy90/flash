## Summary

<!-- Briefly explain what this PR changes and why. -->

Fixes #

## Type of change

- [ ] Bug fix (non-breaking change fixing an issue)
- [ ] New feature (non-breaking change adding functionality)
- [ ] Refactor / performance improvement
- [ ] Documentation / examples
- [ ] CI / build / tooling

## Verification

Run the checks covering your change (CI enforces the full workspace matrix on `main`):

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --workspace -- -D warnings`
- [ ] `cargo test --workspace`
- [ ] `pnpm --filter @flash/dashboard check && pnpm --filter @flash/dashboard test` (and `pnpm --filter @flash/dashboard build` if `apps/dashboard/` changed)
- [ ] `./scripts/hardcode_scan.sh && ./scripts/check-no-private-cloud.sh`

## Invariants & hygiene

- [ ] Keeps local-first behavior (zero outbound network calls in default builds; optional hooks/models stay optional)
- [ ] Introduces no vector embeddings or fuzzy similarity search into engine logic
- [ ] Never describes `suppress` as erasure or deletion
- [ ] Contains no secrets, credentials, or machine-specific local paths
- [ ] MIT contribution sign-off: I wrote this or have the right to submit it under the repository's MIT License (note any AI tools used below)

## Notes for reviewers

<!-- Optional: trade-offs, test output, screenshots, or AI-assistance disclosure. -->
