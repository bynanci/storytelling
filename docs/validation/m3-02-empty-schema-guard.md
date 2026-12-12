<!-- SPDX-License-Identifier: MIT -->
# M3-02 · Reject occupied SQLite schemas before initialization

2026-12-12 · M3-JL05 · [Journal tests](../../crates/storytelling-journal/tests/journal.rs)

When both application ID and user version are zero, the journal may initialize
only an empty SQLite schema. The old table filter missed views, surviving
`sqlite_sequence` tables and ordinary tables named like `sqliteCache`.
In SQL `LIKE`, the underscore in `sqlite_%` matches any single character.
Checking for any schema row removes both exceptions before requesting WAL.

## Reproduction

Run `cargo test --locked -p storytelling-journal --test journal`. Before this
guard, 21 tests passed and all three new foreign database cases returned
success instead of `UnsupportedSchema` (exit 101).

- `view_only_database_is_never_initialized_as_a_journal` creates one view.
- `sqlite_prefixed_user_table_keeps_its_data_and_mode` inserts a sentinel row.
- `leftover_autoincrement_schema_is_not_an_empty_database` drops the sole user
  table, leaving SQLite's internal sequence table.

Each fixture checks the closed database bytes, query result, journal mode,
application ID, user version and absence of leftover WAL, SHM or rollback
sidecars. `empty_file_initializes_and_recognized_journal_reopens_with_its_intent`
checks a zero-byte file, V1 markers, persisted intent, history and WAL after
initialization. Private `:memory:` continues to return `Storage` because it
cannot provide WAL.

The corrected journal passed 24 tests in both debug and release on Linux with
Rust 1.89.0. The real-host test remained ignored. These checks cover closed
synthetic fixtures. They do not guarantee filesystem timestamp preservation,
absence of transient SQLite files, behavior during crash recovery or safety
against another process replacing a file. Existing V1 schema and marker
checks are unchanged. Previously initialized databases need operator review.
