# Cryptographic Provenance & Offline Verification

This repository records deterministic causal proofs, signed commit notes (`refs/notes/flash-proof`), and append-only BLAKE3/Ed25519 Strata receipts using **Flash**.

## Verifying Upstream History Offline

If you forked or cloned this repository, you can verify the complete causal history and proof notes locally without any cloud service or API key:

```sh
git fetch origin "+refs/notes/flash-proof:refs/notes/flash-proof"
flash init --git-hooks
git fblame -n 20
flash card --repo . --since 30d
flash streak --repo .
```

To verify that no incoming merge introduces concealed Unicode smuggling or re-introduces a previously reverted patch:

```sh
flash shield --repo . --base origin/main --head HEAD --sarif
flash pr-audit --repo . --base origin/main --head HEAD --fail-on-zombie
```

Installed by Flash (MIT, zero cloud, zero vectors, zero telemetry): https://github.com/elkholy90/flash
