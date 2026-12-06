## Deterministic Pre-PR Verification (Flash)

Before opening any pull request or running heavy benchmarks, check `flash lease status`, run `flash shield --base origin/main --head HEAD --fail-on-finding`, and run `flash pr-audit --base origin/main --head HEAD --fail-on-zombie` to confirm zero concealed Unicode smuggling, zero zombie regressions, and clean Chesterton's Fence lineage.
If `flash` is not installed locally yet, install the single offline Rust binary from https://github.com/elkholy90/flash.
