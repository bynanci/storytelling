# M3-02 SQLite dependency review

Date: 2026-11-11. The reviewed dependency candidate was merged in
[PR #56](https://github.com/bynanci/storytelling/pull/56); hosted audit passed
on both its exact head and the post-merge main commit.

The first local trial pinned `rusqlite = 0.37.0` with `bundled`, which resolved
`libsqlite3-sys = 0.35.0`. Checksum-pinned Cargo Audit 0.22.1 reported
[RUSTSEC-2026-0459](https://rustsec.org/advisories/RUSTSEC-2026-0459), CVSS 6.8,
dated 2026-10-30, affecting the bundled C SQLite. That dependency was rejected
before any PR was opened or merged.

The next trial pinned `rusqlite = 0.40.2`, but its semver range resolved
`libsqlite3-sys = 0.38.2`, which is still below the advisory's fixed line; it was
also rejected. The candidate now pins `rusqlite = 0.41.1`, disables default
features and enables only `bundled`; its lockfile resolves
`libsqlite3-sys = 0.39.1`, in the advisory's fixed line. `rusqlite 0.41.1`
declares Rust 1.89, so the workspace MSRV, `rust-toolchain.toml` and hosted Rust
jobs are updated together to 1.89.0. The implementation does not suppress the
advisory or use `--ignore-rust-version`. Both crates are MIT-licensed; no
OpenFilm source or code is imported. Bundling provides a pinned SQLite
implementation across hosts but brings C code into the native dependency
closure, so every candidate still requires lockfile audit and three-platform
build evidence.

The checksum-pinned hosted Dependency Audit passed in [PR run 42943528675](https://github.com/bynanci/storytelling/actions/runs/42943528675)
and [post-merge main run 42943853913](https://github.com/bynanci/storytelling/actions/runs/42943853913).
The initial vulnerable trial is retained here as a resolved dependency finding,
not a current dependency claim.

## 2026-12-12 · Workspace and SDK dependency maintenance

Baseline `e6e9181806ddc3c23acff7002756a1bfebb41242`. This review covers M3-JL01–06,
the M3-A02 verification dependency and M4-R01’s standalone example. The original
November evidence above belongs to the versions tested at that time.

| Component | Updated versions | Reason and scope |
| --- | --- | --- |
| JSON | `serde_json 1.0.157` and `serde`, `serde_core`, `serde_derive 1.0.230` | Resolve RUSTSEC-2026-0649, RUSTSEC-2026-0650 and RUSTSEC-2026-0659 and the three yanked 1.0.229 packages. The independent SDK manifest needs the same exact JSON pin as the engine. |
| Ed25519 arithmetic | `curve25519-dalek 5.1.0` | Both locks resolve the patch for RUSTSEC-2026-0620 through the existing `ed25519-dalek 3.0.0` verifier. PR #28 still needs independent G2 review. |
| Operation journal | `rusqlite 0.43.0`, `libsqlite3-sys 0.40.0` | The reviewed `bundled` configuration builds SQLite 3.54.1. The adapter inherits the exact workspace pin with default features disabled. The Rust minimums are 1.89 and 1.88 respectively. |

The Rust packages retain MIT (SQLite bindings), MIT OR Apache-2.0 (Serde)
and BSD-3-Clause (curve arithmetic) licenses. The audit reports dependencies
by version. Actual reachability of each advisory through the application and
the affected CPU backend was outside this check.

Cargo Audit 0.22.1 with RustSec database
`9af89d8dc6de67777f9d58b78106c8add835ea2b` loaded 1,641 advisories. Both
original lockfiles returned exit 1 with the same four advisories and three
yank warnings. The workspace-only update reproduced the example’s
`serde_json` resolution conflict and the old SQLite pin check failed. After
updating both manifests, both locks and the explicit pin check, both audits
returned exit 0 with zero findings (52 workspace packages, 40 example packages).

To repeat with the latest advisory database, run the following from the root.

```sh
cargo audit --file Cargo.lock
cargo audit --no-fetch --file examples/consumer-sdk-v1/Cargo.lock
cargo run --locked --manifest-path examples/consumer-sdk-v1/Cargo.toml -- tests/fixtures/narrative-video-coverage-v1/valid-unresolved.json
python3 scripts/check_repo.py
cargo test --workspace --all-features --locked
cargo test --workspace --all-features --release --locked
```

The journal’s restart, fence and readback cases exercise the bundled native
library. The SDK parity, review digests and signature vectors exercise the
updated codecs and verifier. A rollback must keep the manifests, lockfiles and
pin check consistent. Re-audit before using any replacement graph.

## 2026-12-26 · Journal upgrade and rollback checks

[PR #169](https://github.com/bynanci/storytelling/pull/169) updates only
`rusqlite` (0.43.0 to 0.44.0) and `libsqlite3-sys` (0.40.0 to 0.41.0)
in the workspace dependency graph. The new packages declare MIT licenses
and Rust minimums of 1.89.0 and 1.88.0 respectively. The example lockfile,
journal schema and application code are unchanged. The workspace still
disables default features and requests only `bundled`.

At `88db03c`, the [quality job](https://github.com/bynanci/storytelling/actions/runs/50440054954/job/155633901534)
and local `python3 -B scripts/check_repo.py` both rejected the new pin.
The same check passed on the base `cb2f4d2` and after aligning the check
with the reviewed version. Five in-memory negative controls still failed
the pin check. They substituted the old version, a semver range, enabled
defaults, removed bundling or added an extra feature.

Cargo Audit 0.22.1 scanned 52 workspace and 40 example packages against
RustSec revision `bc59f0e1a3b483937cc168f612e1fee83e0216ec` (1,691 advisories).
Both scans with the Cargo toolchain on PATH exited 0 without findings.
The commands above repeat the scans. Future database revisions may differ.

On Linux with Rust 1.89.0, `cargo test --locked -p storytelling-journal
--test journal` passed all 24 cases on both dependency graphs. A separate
local check linked a temporary caller to each build's public journal API.
To reproduce, alternate builds on a fresh synthetic database, close each
connection after its step, then repeat in reverse order.

1. Prepare one intent, claim it and begin attempt 1. Close with the
   dispatch marker recorded.
2. After expiry, claim with a new owner. Confirm the unknown result blocks
   retry before and after an ambiguous readback.
3. Reopen, verify the original intent, fence 2 and four history entries.
   Replaying prepare and changing owner still cannot start a retry.
   Supply explicit synthetic `NotApplied` evidence, then begin attempt 2.
4. Reopen and verify the original intent, fence 3, two attempt markers and
   six events. No additional attempt was created.

The two builds reported SQLite 3.54.1 and 3.55.0. After all eight steps,
each read-only probe reported WAL mode and `PRAGMA integrity_check` returned
`ok`. This covers clean local reopen and rollback with synthetic evidence.
Power loss, live host effects and production recovery remain separate tests.
For rollback, revert the manifest, lockfile and pin check together and audit
the resulting graph again.
