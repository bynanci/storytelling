<!-- SPDX-License-Identifier: MIT -->
# SK-D01 · Why is the old starter still visible?

[繁體中文](sk-d01-copy-lifecycle.zh-TW.md) · [Operator steps](../PLATFORMS.md#copy-lifecycle) · [#113](https://github.com/bynanci/storytelling/issues/113)

A project stores the skill as an npm development dependency and activates
standalone copies for Codex and Claude Code. During a handoff the producer
installs an update. The editor still sees the earlier instructions. Compare
the complete skill directories before changing either copy.

## Rehearsal

Run `bash scripts/test_skills_cli.sh` at the repository root. The existing
test uses `skills@1.8.1` through npx, which can require an installer download.
The package changes use local tarballs and offline npm commands. This
exercise never starts an agent, accesses a personal installation or publishes.

1. A is the package from the checkout. B differs by a line appended to
   `SKILL.md` in a disposable staging directory. Both have the same development
   version. Only the temporary project contains a sample cut note.
2. After installing B, compare the dependency with B and both agent copies
   with A. The [failing check](https://github.com/bynanci/storytelling/actions/runs/52100076770/job/161098706456) at `6e8569b` found that the Codex
   copy still differed from B. The first mismatch stopped the script.
3. [With explicit refresh](https://github.com/bynanci/storytelling/actions/runs/52100468879/job/161100088753) at `64db7f4`, each copy matched B.
   Restoring A’s manifest and lockfile and running `npm ci` restored A to the
   dependency while the two copies still matched B. A second refresh restored
   both copies. The original lockfile remained byte-identical.
4. Removing the dependency cleared its directory, manifest entry and installed
   package record in the lockfile. Both agent copies still matched A. The
   script moved just those two directories out of discovery and verified
   their contents and the project note. The separate preview sync test
   still passed its original frozen-lockfile check.

The [test](../../scripts/test_skills_cli.sh) ran on hosted Linux with Node
24.22.1. Both development packages are local fixtures. The previous release
candidate, other platforms, account-level installs, linked-copy restoration,
agent reload, clean workstations and rollback of user projects remain
unverified. This supplies development evidence only. #112 and G5 remain open.
