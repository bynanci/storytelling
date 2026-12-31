# 需求與驗收對照

[English](REQUIREMENTS.md) · 繁體中文

作者工作流程請查[跨媒體敘事](#proposed-cross-media-narrative-requirements)或[多模態需求](#multimodal-authoring-and-follow-up-requirements)。下列影片工程紀錄保留各項需求的測試名稱、驗證工具與版本。

M0, finite M1-01/M1-02, bounded M2-01 audit, M2-02 fixed-window planning and
M1-H01–H04's M1-03 source/host proof are accepted on main. Broader host, full-planner and human acceptance remain
separate. Tests are checked by the repository guard.

| ID | Requirement | Implementation owner | Acceptance test |
| --- | --- | --- | --- |
| M0-R01 | Accept valid declared metadata and reused source occurrences | engine/lib.rs | `accepts_declared_plan_and_reused_source` |
| M0-R02 | Refuse unsupported version, unknown and duplicate fields | core/wire.rs + engine | `rejects_unsupported_version`, `rejects_unknown_and_duplicate_json_fields` |
| M0-R03 | Validate IDs, declared hash shape, uniqueness and source references | engine | `rejects_duplicate_identities`, `rejects_missing_source_reference`, `rejects_invalid_identity_and_hash` |
| M0-R04 | Canonical bounded exact rational source time, no float rounding | core/time.rs | `rejects_noncanonical_and_zero_denominator_time`, `compares_large_rationals_without_float_rounding` |
| M0-R05 | Nonempty source ranges within positive declared duration | engine | `rejects_empty_or_reversed_ranges`, `rejects_source_range_outside_declared_duration`, `rejects_zero_duration_and_preserves_input_bytes` |
| M0-R06 | Bound input and collections | CLI + engine | `rejects_malformed_or_oversized_input`, `rejects_empty_and_over_budget_collections` |
| M0-R07 | Deterministic read-only behavior; do not claim media verification | engine + CLI | `accepts_exact_rational_intervals_and_is_deterministic`, `accepts_valid_file_with_machine_readable_output` |
| M0-R08 | Machine JSON and distinct validation/usage/I/O outcomes | CLI | `rejects_bad_source_range_with_exit_one`, `accepts_stdin`, `distinguishes_usage_and_io_failures`, `reports_help_and_version_without_loading_a_project` |

Rust integration tests are under `crates/*/tests`; source-level API compile-fail
doctests also pin the M1-03 private/no-deserialize trust boundary. The source test fixtures are synthetic,
with placeholder hashes; success is strictly declared-metadata validation.

## M1-01 finite importer requirements

Importer IDs use M1-Ixx to preserve the existing M1-Rxx host-handoff requirements.
See the frozen [contract](migration/FINITE_V1.md),
[source/test/evidence record](migration/records/M1-01.md) and
[machine work index](migration/m1-01-work-index.json).

| ID | Requirement / OF-GAP scope | Implementation | Acceptance test |
| --- | --- | --- | --- |
| M1-I01 | Preserve source and occurrence identity, order and user facts / OF-01/04 | engine mapper + retained source snapshot | `repeat_source_preserves_occurrence_order_and_uses_maximum_still_hold`, `locks_selection_story_and_beats_remain_original_declarations` |
| M1-I02 | Exact decimal/source clocks, independent explicit timebase / OF-02 + GAP-03 | decimal.rs + clocks | `exact_decimal_and_exponent_continuity_does_not_infer_ntsc`, `seconds_above_f64_integer_precision_remain_exact_and_u64_max_is_allowed`, `explicit_timebase_is_separate_from_its_agreeing_decimal_declaration` |
| M1-I03 | Strict immutable bounded input/output; OF-03 identity subset, GAP-10 | DTO + budget + mapped-plan cap | `rejects_oversized_input_and_bounded_metadata_depth_strings_keys_and_values`, `compact_source_whose_mapped_plan_exceeds_m0_input_limit_rejects`, `optional_fields_reject_explicit_null_instead_of_erasing_declarations` |
| M1-I04 | Unsupported features explicit, no executable/verified claim / OF-04 | structured errors/losses | `unknown_effect_and_current_animation_reject_with_one_explicit_loss`, `embedded_audio_rejects_and_missing_or_empty_probe_still_blocks_audio_handoff` |
| M1-I05 | Original snapshot and number lexemes unchanged; declarations only / GAP-03/10 | raw snapshot + pure engine | `source_snapshot_preserves_large_numbers_lexemes_and_input_bytes`, `source_snapshot_minification_preserves_escaped_strings_whitespace_and_unicode` |
| M1-I06 | Usable file/stdin CLI, JSON/exit consistency / OF-04 + GAP-16 | CLI composition root | `imports_file_without_modifying_input_or_directory_and_returns_an_m0_plan`, `imports_stdin_with_the_same_result_as_file_input`, `treats_missing_video_media_and_instruction_text_as_opaque_declarations` |

GAP-01 is checked by `provenance_manifest_covers_every_imported_file` in the
repository guard. GAP-02/16 use the pinned six-case source oracle and differential
comparator under `tests/oracles/openfilm-finite-v1`; same-head CI replays frozen
oracle outputs. Synthetic validation does not close real-media/host gates.

## M1-02 finite OTIO requirements

These are format-only requirements. They do not close M1-R01–R03 host/source
gates. See [contract](migration/FINITE_OTIO_V1.md),
[comparison](migration/records/M1-02.md) and [work index](migration/m1-02-work-index.json).

| ID | Requirement / OF-GAP scope | Actual acceptance |
| --- | --- | --- |
| M1-O01 | Native reference/cut/still identity and range mapping / OF-35 subset | `still_emits_native_timeline_track_clip_and_synthetic_hold_reference`, `repeated_source_keeps_distinct_occurrences_order_and_maximum_hold_window`, `video_trim_preserves_exact_source_clock_and_declared_available_duration` |
| M1-O02 | Common exact content clock, safe native values/endpoints/whole duration / OF-02/35 | `fractional_cuts_share_integer_content_clock_without_project_fps_quantization`, `common_denominator_lcm_rejects_even_when_each_input_denominator_is_safe`, `accumulated_timeline_duration_checks_the_safe_integer_boundary_without_rounding`, `exact_safe_integer_boundary_is_accepted_and_larger_native_windows_reject` |
| M1-O03 | Explicit audio/lock choices, honest format capability/loss / OF-36 + GAP-05 subset | `audio_and_lock_losses_are_ordered_and_each_choice_only_accepts_its_own_loss`, `report_retains_import_limitations_and_never_claims_source_host_or_execution_verification`, `unsupported_source_features_keep_import_codes_paths_and_unaccepted_rows` |
| M1-O04 | Original snapshot lexemes and bounded amplified output / GAP-03/10 | `owner_snapshot_is_a_string_preserving_large_integer_decimal_and_opaque_exponent_lexemes`, `bounded_source_with_amplified_repeated_names_rejects_the_final_otio_budget` |
| M1-O05 | Usable direct OTIO stdout, strict loss flags, immutable file/stdin / GAP-14 subset | `exports_a_real_timeline_identically_from_file_and_stdin_without_writing`, `rejects_missing_extra_unknown_duplicate_and_misplaced_arguments_with_usage_two`, `preserves_numeric_lexemes_inside_the_source_snapshot_json_string` |
| M1-O06 | Actual source and official parser semantic conformance / GAP-02/16 | `tests/oracles/otio-finite-v1/verify.py`: six pinned TS cases plus two direct Rust fixtures, official 0.18.1 parse/write/read; no media URI dereference |

## M2-01 bounded brief audit requirements

M2-Bxx identifies this declared-constraint audit subset separately from the
M2-R01 full-planner goal. The bounded M2-B01–B06 scope is accepted through
merged PR #17; no release, host or full-planner status follows from this audit. See the frozen
[contract](migration/STORY_BRIEF_V1.md),
[source comparison record](migration/records/M2-01.md),
[per-file provenance](migration/provenance-m2-01.json) and
[complete requirement/test mapping](migration/m2-01-work-index.json).
[Tracking issue #14](https://github.com/bynanci/storytelling/issues/14) owns this
bounded slice; verification and acceptance completed in merged PR #17; issue #14 is checked and closed.

| ID | Implemented bounded requirement | Implementation | Representative actual tests |
| --- | --- | --- | --- |
| M2-B01 | Manual choices stay hard required membership/order; include/order members are required; keep declaration order and every edge origin | core/brief.rs + engine/brief.rs | `missing_manual_choices_remain_required_and_ordered_instead_of_being_filtered`, `include_and_order_members_promote_required_assets_with_all_ordered_origins`, `duplicate_edges_retain_each_declaration_origin_without_reordering` |
| M2-B02 | Typed missing-reference, required/excluded and actual-cycle conflicts retain stable paths/order and conflicting choices | engine audit + brief/cycle.rs | `unknown_exclusions_and_repeated_reference_declarations_get_typed_conflicts`, `conflicting_fixture_has_stable_hard_diagnostic_order_and_required_origin_paths`, `cycle_witness_is_actual_and_excludes_acyclic_prefix_and_downstream_nodes` |
| M2-B03 | Preferences stay soft; exact positive rational target and Unicode intent remain declarations, with no duration analysis or text execution | core preferences + engine audit | `preference_warnings_preserve_values_and_never_relax_hard_requirements`, `positive_canonical_target_duration_is_preserved_without_feasibility_analysis`, `unicode_and_instruction_shaped_intent_remain_verbatim_inert_text` |
| M2-B04 | Strict supported version/shape/ID boundary; refuse unknown, duplicate, null or unsupported declarations | core DTOs + engine validation | `unknown_fields_and_unsupported_constraint_families_reject_strictly`, `duplicate_json_fields_reject_at_root_and_each_nested_object`, `future_version_is_probed_before_domain_validation_and_required_fields_are_strict` |
| M2-B05 | Bounded input, intent, collections, aggregate references, diagnostics and output; iterative traversal, deterministic results and immutable bytes | engine validation/audit + iterative cycle helper | `aggregate_reference_budget_accepts_8192_and_refuses_8193`, `combined_diagnostic_budget_accepts_256_and_errors_instead_of_truncating_at_257`, `full_depth_acyclic_order_and_large_origin_report_stay_within_output_budget`, `input_bytes_and_semantic_array_order_are_unchanged_and_reports_are_deterministic` |
| M2-B06 | Read-only explicit file/stdin CLI, one-line typed JSON and stable exits; scope is audit only; selected source policies have a finite differential comparator | CLI composition root + policy oracle | `fixture_reports_only_declared_consistency_without_a_planned_selection`, `audits_file_and_stdin_identically_without_changing_the_input_or_directory`, `reports_typed_hard_conflicts_with_exit_one_and_keeps_manual_choices`, `redacts_missing_input_file_with_io_exit_three` |

The machine index maps all 22 engine and 7 CLI tests. Actual pinned source
outcomes and the differential comparator live under
[the ten-case policy oracle](../tests/oracles/story-brief-v1/README.md). Only hard
membership/order/reference/conflict policy is compared. The brief schema,
preferences and typed diagnostics are downstream design. A consistent audit
checks declared rules; it does not prove composition feasibility or choose shots.


## M1-03 bounded source and FilmCraft proof

See [25 fps contract](migration/FILMCRAFT_25_V1.md),
[evidence record](migration/records/M1-03.md) and
[work index](migration/m1-03-work-index.json).

| ID | Requirement / boundary | Actual acceptance |
| --- | --- | --- |
| M1-H01 | Native SHA-256 of ≤16 MiB explicit bytes / GAP-04 and OF-29 subset | `accepts_independent_sha256_vectors_and_owns_verified_bytes`, `rejects_mismatched_and_noncanonical_expected_hashes`, `accepts_exact_buffer_budget_and_rejects_larger_before_hash_syntax` |
| M1-H02 | Explicit file/stdin verification; metadata-only receipts; no project URI access | `accepts_explicit_source_bytes_with_metadata_only_receipt`, `rejects_bad_source_evidence_without_leaking_input`, `distinguishes_source_usage_and_io_errors`; compile-fail private/no-deserialize API examples |
| M1-H03 | Actual pinned host 25 fps import, exact native ranges, default intrinsic effects and external ID mapping / M1-R01 subset | `tests/oracles/filmcraft-25-v1/run.py`, complete checked native baselines, `test_checks.py` semantic rejection tests |
| M1-H04 | Actual CPU H.264 192×108 preview, 45 exact PTS, 20/5/20 colors, save/reopen/OTIO reimport and unchanged inputs | Same harness and committed `tests/oracles/filmcraft-25-v1/evidence.json`; source/hash/host identities are observed evidence, not approval |

## M2-02 fixed-window planning requirements

The bounded M2-P01–P06 scope is accepted via merged PR #22 after all 10 same-head
checks; issue #20 is fully checked and closed completed. See [profile](migration/FIXED_WINDOW_PLANNER_V1.md),
[record](migration/records/M2-02.md), [work index](migration/m2-02-work-index.json)
and [component inventory](migration/provenance-m2-02.json).

| ID | Requirement | Actual verification |
| --- | --- | --- |
| M2-P01 | Required/manual membership and precedence are never relaxed; typed conflicts/missing candidates and hard budgets remain explicit | `emits_an_actual_m0_plan_with_deterministic_ids_and_immutable_source_facts`, `preserves_manual_and_explicit_order_with_global_reason_paths_and_catalog_order`, `rejects_hard_brief_conflicts_without_filtering_unknown_or_excluded_choices` |
| M2-P02 | Optional preference/score/ASCII selection is deterministic, skips actual capacity failures and keeps target soft | `optional_ranking_uses_preference_then_signed_score_then_ascii_id`, `too_long_optional_is_skipped_while_a_later_fitting_asset_is_selected`, `skipped_reasons_prioritize_exclusion_then_met_target_over_other_limits` |
| M2-P03 | Exact common integer clock, immutable windows/placements and bounded u64 arithmetic without rounding | `fractional_windows_preserve_source_offsets_and_exact_accumulated_placements`, `exact_u64_maximum_total_is_admitted_without_float_conversion`, `required_overflowing_total_rejects_and_oversized_optional_skips_without_addition` |
| M2-P04 | Strict schemas/declarations/input/candidate/output budgets and nonempty real M0 plan | `future_schema_is_probed_and_nested_unknown_missing_null_fields_reject`, `duplicate_json_fields_are_rejected_at_root_candidate_and_time_boundaries`, `invalid_hash_times_ranges_and_hard_bounds_keep_precise_domain_errors` |
| M2-P05 | Read-only real file/stdin CLI, typed JSON/exits, existing validator consumer, option-input grammar and no runtime tools | `plans_file_and_stdin_identically_without_mutating_input_or_directory`, `emitted_nested_plan_is_accepted_by_the_actual_m0_cli`, `hard_conflicts_emit_typed_global_paths_without_a_partial_plan` |
| M2-P06 | Actual selected source invariants, hash-pinned synthetic oracle, explicit differences and complete declaration evidence | `tests/oracles/fixed-window-planner-v1/compare.py`:12 actual pinned cases, exact timings and classified policy deltas |

Complete test mapping is in the work index; M2-R01 full solver feasibility remains broader.

## M2-02/O1 ordering optimisation

The private scheduler preserves the accepted fixed-window v1 profile. It reduces
repeated readiness scans while retaining admission-priority order and exact errors.
See [record](migration/records/M2-ORDER-OPT.md),
[work index](migration/m2-order-opt-work-index.json) and
[provenance](migration/provenance-m2-order-opt.json). Final delivery status is in
[issue #33](https://github.com/bynanci/storytelling/issues/33).

| ID | Requirement | Actual test / evidence |
| --- | --- | --- |
| M2-O01 | Preserve minimum-ready admission priority and no-partial-plan errors | `compares_every_four_vertex_graph_with_brute_force_priority_order`, `newly_ready_earlier_admission_precedes_already_queued_vertex`, `rejects_unselected_endpoints_self_edges_and_cycles_without_partial_order`, `newly_unblocked_required_asset_keeps_admission_priority_in_the_full_report` |
| M2-O02 | Heap-based scheduling within existing graph limits, with descriptive performance evidence | `maximum_candidate_graphs_keep_every_vertex_and_precedence`, `benchmark_ordering` (manual, informational, no timing assertion) |
| M2-O03 | Keep frozen/live source conformance, pure dependency boundary and cross-platform checks | Existing planner comparison, live shadow, per-file provenance and CI; full mapping in the work index |

## M2-02/O2 exact-clock construction optimisation

The private constructor preserves the existing exact-time and failure contract.
See [record](migration/records/M2-CLOCK-OPT.md),
[work index](migration/m2-clock-opt-work-index.json) and
[provenance](migration/provenance-m2-clock-opt.json). Final delivery is tracked by
[issue #35](https://github.com/bynanci/storytelling/issues/35).

| ID | Requirement | Actual test / evidence |
| --- | --- | --- |
| M2-CT01 | Error-only diagnostic formatting, exact reduced times and unchanged LCM/field error precedence | `successful_cached_scaling_never_formats_an_error_path`, `cached_scaling_formats_the_precise_failure_path_once`, `fractional_clock_preserves_exact_windows_and_reduced_placements`, `clock_error_priority_keeps_the_full_lcm_pass_before_scaling` |
| M2-CT02 | Generated/supported-size compatibility with the previous factory and descriptive performance measurements | `generated_canonical_clock_inputs_match_the_accepted_implementation`, `full_candidate_budget_cache_and_empty_private_clock_keep_exact_results`, `benchmark_clock_cache` (manual, no timing assertion) |
| M2-CT03 | Retain frozen/live source conformance, provenance and cross-platform gates | Existing fixed-window comparison/live shadow; complete mappings in the work index |

## M2-03 selected-domain live shadow requirements

The scoped live shadow is accepted via merged PR #26. It invokes
actual pinned source and native binaries; it does not add a product runtime.
See [profile](migration/PLANNER_SHADOW_V1.md), [record](migration/records/M2-03.md),
[work index](migration/m2-03-work-index.json) and [per-file inventory](migration/provenance-m2-03.json).
Python test symbols are individually recorded and AST-checked; the repository guard
checks their requirement IDs and verification artifact paths. All ten same-head
hosted checks passed; the comparison record preserves the accepted identities.

| ID | Requirement | Actual verification artifact |
| --- | --- | --- |
| M2-S01 | Seeded exact shared-domain admission, ordering/capture constraints and immutable input cases | `cases.py`, `test_shadow.py` |
| M2-S02 | Actual pinned source producer, strict schemas/error families/metadata and no source mutation | `producer.mts`, `test_producer.py` |
| M2-S03 | Exact source/native semantics, canonical literal delta/refusal probes and reject unregistered pairings | `compare.py`, `test_shadow.py`, `mutation-baselines.json` |
| M2-S04 | Bounded full-duplex process I/O, global/per-child budgets and owned-group reaping | `process.py`, `test_process.py` |
| M2-S05 | Actual live run/provenance/validator/failed evidence and CI test-only closure | `run.py`, `test_orchestration.py` |
| M2-S06 | Actual completed PR classification/register/lifecycle metadata with preserved history | `PR_REGISTER.md`, `pr-register.json` |

## Merged PR #28 approval-identity candidate (not accepted)

The following M3-A requirements describe a separate merged candidate, not the
canonical proposed M3-01/P1 finite-OTIO review-binding task tracked in
[`M3-01-NEXT`](migration/M3-01-NEXT.md). They do not establish G2 acceptance,
trusted human authorization, replay protection or host execution. Independent
G2 review is pending. Implementation and verification evidence are in the
[candidate work index](migration/m3-01-approval-candidate-work-index.json),
[record](migration/records/M3-01-approval-candidate.md) and
[validation](validation/m3-01-approval-candidate.md).

| ID | Candidate requirement | Verification | State |
| --- | --- | --- | --- |
| M3-A01 | Bind exact proposal/artifact bytes, verified source identities, project, declared host claims/capabilities and accepted losses | Candidate work index and approval integration tests | Implemented on PR #28; not accepted |
| M3-A02 | Strict bounded Ed25519 verification returns an opaque result and rejects tampering, malformed data and untrusted signer bindings | Candidate work index and approval integration tests | Implemented on PR #28; independent G2 pending |
| M3-A03 | A valid signature does not establish human authorization, durable replay safety or host execution | Candidate API-boundary review, compile-fail examples and work index | Candidate scope; broader requirements remain open |

## M3-01/P1 accepted bounded finite-OTIO review binding

The bounded first profile follows the [M3-01 contract and source map](migration/M3-01-NEXT.md)
and [issue #27](https://github.com/bynanci/storytelling/issues/27). M3-RB01–RB07 are accepted
for this scope by the signed [G2 acceptance record](migration/records/M3-01-G2-ACCEPTANCE-2026-11-08.md).
This does not accept broader M3-01 or PR #28. The implementation binds a caller-provided
composition byte slice to an importer plan, its OTIO serialization, the complete OTIO report
and declared context; it does not implement trusted approval.

| ID | Accepted bounded requirement | Implementation | Actual tests / evidence |
| --- | --- | --- | --- |
| M3-RB01 | Deterministic versioned SHA-256 identity commits to typed plan, OTIO artifact, full loss report, profile/compiler and context | `core/source_evidence.rs`, `engine/review_binding.rs` | `same_input_produces_stable_opaque_binding_and_check_recompiles_current_artifact` asserts the fixed cross-platform golden vector; `semantic_shot_order_change_invalidates_plan_and_compiled_artifact_binding` |
| M3-RB02 | Import and compile from one exact composition input; artifact is regenerated during freshness checks, never accepted as caller-supplied digest evidence | `engine/review_binding.rs` | `changed_composition_and_each_declared_context_field_are_reported_stale`, `semantic_shot_order_change_invalidates_plan_and_compiled_artifact_binding` |
| M3-RB03 | Strict bounded context/record schemas, exact identifiers/digests, sorted unique choices/capabilities and required compiler capabilities | `core/review.rs`, `engine/review_binding.rs` | `context_parser_rejects_unknown_duplicate_unsorted_and_over_budget_values`, `json_depth_scanner_accepts_exact_limit_and_ignores_string_contents`, `json_depth_and_record_byte_budgets_are_enforced_before_deserialization`, `exact_context_and_record_byte_limits_are_accepted`, `capability_collection_accepts_exact_limit_and_rejects_limit_plus_one`, `context_must_declare_compiler_required_capabilities_and_record_digest_is_checked` |
| M3-RB04 | In-process result has private fields and cannot be constructed, mutated or deserialized through public API | `engine/review_binding.rs` | Four compile-fail examples on `BoundReviewV1`; `same_input_produces_stable_opaque_binding_and_check_recompiles_current_artifact` |
| M3-RB05 | No self-approval: portable records are untrusted and authority/evidence flags stay false; forged true claims reject | `core/review.rs`, `engine/review_binding.rs` | `review_record_rejects_unknown_duplicate_forged_claims_and_invalid_digests`, `same_input_produces_stable_opaque_binding_and_check_recompiles_current_artifact` |
| M3-RB06 | Compare a supplied current composition/context and identify changed fields; do not claim authoritative time, revocation, replay or request consumption | `engine/review_binding.rs` | `changed_composition_and_each_declared_context_field_are_reported_stale`, `every_declared_context_field_has_a_stable_stale_identifier`, `semantic_shot_order_change_invalidates_plan_and_compiled_artifact_binding` |
| M3-RB07 | Read-only file/stdin CLI with path-free errors, stable usage/I/O/domain exits and unchanged explicit inputs | CLI composition root | `prepare_and_check_are_read_only_and_stale_is_a_successful_report`, `prepare_review_reads_composition_from_stdin_but_context_remains_an_explicit_file`, `review_commands_keep_usage_and_io_errors_distinct_and_path_free`, `review_cli_reads_arguments_before_domain_validation_and_keeps_error_order`, `direct_review_api_error_precedence_is_size_record_context_then_compile` 補充[共用 CLI 檔案輸入修正](validation/cli-file-input.zh-TW.md)：`scripts/test_cli_file_input.py` 對 33 個明確檔案位置驗證 FIFO／目錄不阻塞、一般檔案／stdin 重播與原大小錯誤；不提供路徑隔離或 TOCTOU 保護。 |

The portable record digest detects accidental/tampered field changes but is not a MAC or signature;
the current caller can create a self-consistent record. A supplied context's host fingerprint and
capabilities are declarations, not observations. Exact artifact linkage applies only to the one
composition slice passed to importer+compiler and does not establish verified source provenance or
connect the fixed-window planner to OTIO. Hosted dependency audit, three-platform same-head CI,
all existing repository regression/oracle lanes and the six exact-head hosted gates passed for
PR #32 head `2e7662405a49698be1ebee2136f54ab539ef7c2e` (run 42425697537). A bounded paired
OpenFilm `NleHandoffService.review/publish` and Rust CLI runtime oracle now runs on the pinned
synthetic finite composition; its outcomes and limits are in the [runtime record](migration/records/M3-01-RUNTIME-ORACLE-2026-11-08.md).
The encoding intentionally differs and no full source parity is claimed. The historical
functional RED was unproven and is explicitly waived as a blocker in the signed acceptance
record; it is not represented as a test that passed. See the [M3-01 work index](migration/m3-01-p1-work-index.json).

## M3-01/P2 selected proposal to actual read-only OTIO (merged bounded delivery)

The [contract](migration/PLANNER_OTIO_REVIEW_V1.md) and
[work index](migration/m3-planner-review-work-index.json) implement the requested
planner bridge independently of PR #28 acceptance. All guarantees refer to supplied
declarations and the exact generated artifact, not source media or human approval.

| ID | Acceptance | Automated evidence |
| --- | --- | --- |
| M3-PB01 | Same snapshot and chosen fixed-window proposal produce reproducible actual OTIO; native/metadata-only/rejected semantics are explicit | `story_review_connects_actual_planner_output_to_exact_otio_without_source_or_host_writes`, `story_review_compiles_selected_subset_and_order_and_binds_the_exact_owned_artifact`; official oracle |
| M3-PB02 | Any supplied asset/URI/hash, selected cut/order, proposal byte or accepted-loss/context change makes the old bundle stale or rejects it; displayed-artifact tampering rejects | `story_review_invalidates_asset_cut_loss_and_detects_displayed_artifact_tampering`, `story_review_is_stale_when_proposal_bytes_change_even_if_the_selected_plan_does_not` |
| M3-PB03 | Unsupported audio/effects reject even with picture-only choice; stills retain zero-origin bounded holds | `story_review_rejects_unsupported_audio_effects_missing_loss_choices_and_bad_cli_usage`, `story_review_preserves_still_hold_and_rejects_still_source_offsets` |
| M3-PB04 | Strict whole planner output and nested DTOs; matched asset declarations; opaque immutable result; forged authority and composition-only record reject | `story_review_rejects_unknown_duplicate_forged_or_inconsistent_proposals`, `story_review_requires_snapshot_asset_identity_duration_and_declared_capabilities`, `story_review_rejects_forged_bundle_claims_and_never_accepts_a_composition_only_record`; compile-fail doctests |
| M3-PB05 | Bound all input/output sizes/depth; refuse malformed/unknown/duplicate data with stable field-only diagnostics | `story_review_preflights_every_size_and_accepts_exact_snapshot_and_bundle_limits`; existing OTIO expansion tests |
| M3-PB06 | Actual CLI file/stdin flow works with empty external-tool PATH and unchanged Catalog/project/input sentinels; no host calls | `story_review_connects_actual_planner_output_to_exact_otio_without_source_or_host_writes`; official oracle |
| M3-PB07 | Export and freshness paths share compile/bind semantics while avoiding unused portable-bundle serialization; artifact bytes and freshness identity remain unchanged | `story_review_compiles_selected_subset_and_order_and_binds_the_exact_owned_artifact`, `story_review_invalidates_asset_cut_loss_and_detects_displayed_artifact_tampering`; same-head CI |

The bounded M3-02 journal implementation is traced separately below. It does not
call a host or make a `NotApplied` observation true. The M3-03 proof covers an
already-applied import whose response is lost after the host exits. The production
executor still must handle requests that remain in flight, establish process
quiescence before any retry, and stop on unresolved or ambiguous readback. M4's
reference application feature flag follows accepted journal/executor readback, with one writer.

## SQLite operation journal

首次回讀收據的相容修正與實際 RED／GREEN 見[獨立紀錄](validation/m3-02-readback-receipt-collision.zh-TW.md)，不新增執行權限或 #103 核准。

The [M3-02 contract](migration/M3-02-OPERATION-JOURNAL.md) defines the accepted,
bounded non-executable storage adapter delivered in PR #56. It does not complete
FilmCraft execution/readback or PR #28 G2 acceptance.

| ID | Acceptance | Implementation | Regression evidence |
| --- | --- | --- | --- |
| M3-JL01 | Persist exact operation, request key, project, review-binding digest and artifact digest; exact replay is idempotent and changed identity rejects | `crates/storytelling-journal/src/lib.rs` | `exact_review_and_artifact_identity_survive_restart_and_idempotent_prepare`, `reused_idempotency_key_with_changed_review_or_artifact_is_rejected` |
| M3-JL02 | Persist attempt identity and dispatching state before any host call; restart after a committed marker recovers as unknown | `crates/storytelling-journal/src/lib.rs` | `crash_after_dispatch_marker_recovers_unknown_and_never_retries_without_readback`, `ambiguous_readback_sharing_response_digest_is_recorded_once_and_survives_restart` |
| M3-JL03 | 持有期與嘗試編號只增不減，拒絕舊持有人和先前嘗試的遲到回覆或回讀。較短的續約不得造成提早接手。 | `crates/storytelling-journal/src/lib.rs` | `crash_after_dispatch_marker_recovers_unknown_and_never_retries_without_readback`, `stale_owner_and_late_attempt_response_cannot_overwrite_newer_state`, `short_renewal_cannot_force_early_recovery_of_an_in_flight_attempt`, `delayed_renewal_preserves_the_longer_deadline_across_connections` |
| M3-JL04 | Unknown/reported/partial outcomes do not authorize another attempt; only explicit current-attempt NotApplied readback permits retry, and newer conflicting readback can block it before retry | `crates/storytelling-journal/src/lib.rs` | `unknown_response_and_applied_response_never_enable_a_retry`, `crash_after_dispatch_marker_recovers_unknown_and_never_retries_without_readback`, `a_fresh_conflicting_readback_before_retry_keeps_the_attempt_blocked` |
| M3-JL05 | Busy write is atomic/retryable after lock release; unrelated SQLite schemas reject before journal-mode/schema mutation | `crates/storytelling-journal/src/lib.rs` | `busy_write_leaves_no_partial_record_and_succeeds_after_lock_release`, `foreign_database_is_rejected_without_changing_its_schema_or_journal_mode` |
| M3-JL06 | 檢查識別碼、小寫摘要、時間戳記及租約長度。逐筆限制嘗試、回讀與事件數量，保留其他操作的可用性。無法延長期限的續約也須通過輸入及狀態檢查。 | `crates/storytelling-journal/src/lib.rs` | `invalid_identity_hash_and_time_limits_are_rejected_at_the_boundary`, `attempt_count_limit_is_per_operation_and_does_not_block_other_operations`, `repeated_ambiguous_readbacks_have_a_per_attempt_bound`, `first_ambiguous_readback_sharing_response_digest_consumes_readback_budget`, `renewal_checks_input_and_terminal_state_even_for_shorter_deadlines` |

The observed initial RED was three executed tests panicking at the unimplemented
journal operation; after the storage implementation they passed. A later
late-readback, ambiguous-readback-bound, conflicting-readback and unrelated-db
regressions each failed before their respective safety checks were added, then
passed. PR #56 exact-head CI and post-merge main CI passed all six jobs; see the
[validation record](validation/m3-02-operation-journal.md). No host/editor was invoked.

Known limits: executor IDs and timestamps are caller supplied; journal fencing
cannot stop a previously dispatched host call; a `NotApplied` observation is
trusted input and is safe for retry only after a production host adapter proves
the old request is no longer in flight. That quiescence gate remains open after
the bounded M3-03 proof. No exactly-once effect, trusted approval or key
authorization is claimed.

<a id="m3-03-isolated-filmcraft-execution"></a>

## M3-03 isolated FilmCraft execution proof

The [M3-03 profile](migration/M3-03-ISOLATED-FILMCRAFT.md) and
[work index](migration/m3-03-filmcraft-work-index.json) track an initial
test-only execution/readback slice. It does not add a product executor command,
trusted approval, retry policy or cross-platform FilmCraft support.

[M3-07／#106 支援範圍](validation/m3-07-filmcraft/README.zh-TW.md)區分 M1-H03–04 的預覽與 M3-XE01–06 的單鏡頭證據。六項候選版本檢查仍需實際原生狀態、操作員比對及維護者決議。

| ID | Acceptance | Implementation | Regression evidence |
| --- | --- | --- | --- |
| M3-XE01 | Regenerate and freshness-check the selected proposal, snapshot, context and exact OTIO bytes before a synthetic host operation | Pinned integration oracle | `isolated_import_with_lost_reply_is_journaled_unknown_then_resolved_by_native_readback`; machine evidence |
| M3-XE02 | Persist project-creation and import identity, owner/fence and attempt marker before each host mutation; recover the final states after reopening SQLite | Test-only adapter calls M3-02 journal API | `isolated_import_with_lost_reply_is_journaled_unknown_then_resolved_by_native_readback`, `exact_review_and_artifact_identity_survive_restart_and_idempotent_prepare` |
| M3-XE03 | Lost successful import response becomes durable unknown; native readback matches exact 25 fps clip/source ranges before recording applied-observed | FilmCraft v0.18.0 Linux oracle | `isolated_import_with_lost_reply_is_journaled_unknown_then_resolved_by_native_readback`; [evidence](../tests/oracles/m3-03-filmcraft-v1/evidence.json) |
| M3-XE04 | No duplicate apply or Undo; terminal readback cannot be overwritten by a late response | Journal fence plus host proof | `isolated_import_with_lost_reply_is_journaled_unknown_then_resolved_by_native_readback`, `stale_owner_and_late_attempt_response_cannot_overwrite_newer_state` |
| M3-XE05 | All write paths are new files under a fresh run root; no existing project or source catalog is opened | Oracle preflight and isolated FilmCraft data directory | [oracle README](../tests/oracles/m3-03-filmcraft-v1/README.md), machine evidence |
| M3-XE06 | Ambiguous outcome cannot begin another attempt; existing journal failure regressions remain portable across workspace CI | Accepted M3-02 state machine | `unknown_response_and_applied_response_never_enable_a_retry`, `repeated_ambiguous_readbacks_have_a_per_attempt_bound` |

The lost-response fault is injected only after the FilmCraft subprocess has
exited successfully. It does not demonstrate a hung host or safe retry following
NotApplied. The actual host proof is Linux-only; Windows/macOS run the journal
regressions and compile the ignored integration test. Review freshness remains
distinct from human approval: the proof explicitly records approval_granted=false
and executable=false. The production executor and PR #28 G2 gate remain open;
see the [validation record](validation/m3-03-filmcraft-execution.md).

<a id="remaining-breadth-and-future-requirements"></a>

## M3-04 執行契約提案（G2 待審）

下列為提案需求，尚非實作測試結果。[ADR 0011](adr/0011-production-execution-contract-v1.md)及[設計／案例／工作包](validation/m3-04-execution-contract.md)追溯至[合成案例](../tests/fixtures/execution-contract-v1/cases.json)。設計向量檢查不能代替正式契約測試或人工驗收。

[W01 實作紀錄](validation/m3-04-w01.zh-TW.md)分列 M3-EX01–08 的已測項目、合成觀測與尚未執行的生命週期測試。若結果有多處錯誤，應先檢查明列的收據版本，再按欄位順序指出第一個需要補齊的識別碼或佐證。最終 G2 另審。

| ID | Proposed requirement | Designed cases (not passing runtime tests) |
| --- | --- | --- |
| M3-EX01 | Immutable P2-derived identity | EX01, EX03, EX27 |
| M3-EX02 | Current local approval, expiry/revocation and grant consumption | EX02, EX06–EX10 |
| M3-EX03 | Observed host/target/source binding; explicit prior provisioning | EX04–EX05, EX29, EX37 |
| M3-EX04 | Project and operation fences, idempotency, atomic persistence | EX11–EX13, EX21–EX22 |
| M3-EX05 | Unknown quarantine, quiescence and no automatic retry | EX14–EX16, EX20, EX23 |
| M3-EX06 | Complete correlated readback and final quiescence | EX17–EX19, EX28 |
| M3-EX07 | Strict bounded wire and deterministic diagnostics | EX24–EX26, EX30–EX36 |
| M3-EX08 | Existing-format/API/database compatibility; no implicit host calls | All cases and existing regressions |

M3-06／#105 的[復原手冊](validation/m3-06-recovery/README.zh-TW.md)對照 M3-EX04–06。[五項文件檢查](validation/m3-06-recovery/checks.md)涵蓋 13 個預期結果與兩種相反觀察。[程序退出測試](validation/m3-06-recovery/interruptions.zh-TW.md)以合成剪輯與 SQLite 事件寫入失敗檢查 M3-JL02–06。同一程序同時跑兩次相同案例時，即使讀到的時間完全相同，也要分開記錄模擬剪輯。清理其中一個測試的暫存資料夾不得影響另一個。回讀額度用盡或新證據有爭議時，即使已保存的快照顯示未套用，測試在重啟及換人後仍須攔下第二次派送。實機中斷與不重複套用仍待驗證。

<a id="唯讀-typescript-transport-提案m4-r02"></a>

## 唯讀 TypeScript 傳輸（M4-R02）

M4-R02／[M4-02 #108](https://github.com/bynanci/storytelling/issues/108)對照
[ADR 0014](adr/0014-readonly-process-transport-v1.md)、
[候選設計包](proposals/m4-02-readonly-transport/README.zh-TW.md)、
[自有 API／views](proposals/m4-02-readonly-transport/types.md)與
[TS-G01–TS-G12 驗收計畫](proposals/m4-02-readonly-transport/test-plan.md)。
M4-R02.1–M4-R02.8 涵蓋型別／版本、八入口等價、完整診斷、可攜隱私、
上限與取消、獨立用戶端、既有回歸及工程成本量測。使用者已採納
#151 在 `999de22` 的 [G2 設計](validation/m4-02-transport-g2.md)。
[實作驗證](validation/m4-02-transport.zh-TW.md)將 64 項案例說明對照至
測試、檢查與量測。[Node.js 用戶端](../examples/typescript-consumer-v1/README.zh-TW.md)
須指定可信任的本機執行檔。既有八項介面操作、來源格式、識別值和舊 CLI 行為不變。

## 敘事功能與後續需求

<a id="proposed-cross-media-narrative-requirements"></a>

### 跨媒體敘事需求

[設計依據](WHY_STORYTELLING.zh-TW.md)說明作者要做哪些決定。[敘事任務](../TASKS.zh-TW.md#cross-media-narrative-backlog)列出實作順序。每項 PR 須附使用者給 [Skill](../skills/storytelling/SKILL.zh-TW.md) 的請求及實際產物。驗證自動化行為時，請附輸入、命令、輸出及退出碼。評估作者的使用結果時，請附真人觀察。

| 需求／任務 | 使用者要完成的事 | 驗收依據 |
| --- | --- | --- |
| N-R01／N-01 | 說出對象、目的與自己提供的細節。 | [作者試用包](narrative/N-01-AUTHOR-STUDY.zh-TW.md)以提交 `260485b2ff5b8d7b46215004e21a5bb1a37e6dfb` 為基準。使用 S01 至 S04 製作口述及兩款構圖。C01 只屬於 A。U01 是尚無佐證的商業主張。試用包提供相同的身分修訂題、四項指標與決策門檻。五位作者完成配對試用。詳見 [N-R01 結果與 G0–G1 繼續決定](https://github.com/bynanci/storytelling/issues/48#issuecomment-6798756961)。另有[盲讀與改稿流程](../examples/evaluation/README.zh-TW.md)及空白紀錄表。 |
| N-R02／N-02 | 用獨立版本的敘事文件描述素材與關係。作者無須提供媒體檔或時間資訊。 | [ADR 0005](adr/0005-independent-narrative-document-v1.md)、[V1 規格](narrative/NARRATIVE_DOCUMENT_V1.md)、[JSON Schema](../contracts/narrative-document-v1.schema.json)與[成對測試案例](../tests/fixtures/narrative-v1/README.md)定義支援範圍。口述與構圖可共用來源。允許雙向聯想。強制順序成環、引用遺失或過期、重複欄位、未知版本或超量都要回報。相容性清單涵蓋影片 JSON、CLI、既有匯入格式、OTIO 與雜湊。PR #71 的送審版本通過 CI。修正 P2 循環診斷後，自動複查沒有待處理項目。維護者在 #50 採用此契約。 |
| N-R03／N-03 | 用同一來源產出一份口述與兩款構圖。 | `render-narrative` 讀取 [V1 範例](../tests/fixtures/narrative-v1/n03-authoring-v1.json)。[驗證紀錄](validation/n03-narrative-cli.md)列出三份輸出。全景與近景各自保留來源 ID，C01 只出現在全景。測試涵蓋無媒體輸入、檔案與標準輸入重播、原檔與暫存目錄不變。引用不存在時回傳 JSON 錯誤及退出碼 1。引擎測試涵蓋 N-02、順序、來源、位元組數與深度限制。開發者在實作前記錄失敗測試。影片 V1 與官方 OTIO 回歸另有紀錄。自動化結果與作者試讀分開記錄。 已在同一紀錄附上請求者檢視、修訂文件 revision 2 及僅供近景的 C02 提案；比較性真人結果仍未觀察。 |
| N-R04／N-04 | 保留多款草稿，找出一項修訂影響的版本。 | [修訂契約](narrative/NARRATIVE_REVISION_LEDGER_V1.md)、[格式](../contracts/narrative-revision-ledger-v1.schema.json)、[案例](../tests/fixtures/narrative-v1/n04-revision-history-v1.json)與[驗證紀錄](validation/n04-narrative-revisions.md)可供重播。修訂 S02 影響口述與兩款構圖。審閱後再修訂 C01，只影響構圖 B。歷史保留來源、變體及宣告的作者選擇。提案事件不可夾帶決定。CLI 只計算直接引用，無法驗證決定者身分。PR #76 於 `9eb12eefe41ef965acee1f5e78e373e3b782372c` 合併；同一提交與合併後 CI run #218 的已設定檢查均通過。真人檢視仍待完成。 |
| N-R04 · 修訂重播 | 保留錯誤優先序、歷次來源快照及變體宣告順序。 | [重播驗證](validation/n04-revision-performance.md)涵蓋 `ledger_checks_raw_keys_then_version_then_suggestion_before_typed_shape` 與 `repeated_source_change_marks_only_active_direct_refs_in_variant_order`。 |
| N-R05／N-05 | 寫出商業文案大綱並檢視措辭依據。 | `audit-copy-claims --report-v2` 讀取虛構產品文案與 N-04 修訂簿。試行組 10→8 分鐘與所有團隊 20% 兩句都引用 PILOT_LOG@1，引用皆 current，但仍須真人審查。CLI 預期輸出測試涵蓋有效、缺漏、懸空及舊版來源；來源修訂只列出兩句相依主張，保留原措辭、歷史／目前文字及未受影響提案。維持嚴格 JSON、唯讀重播、影片與 OTIO 回歸。[契約](narrative/COMMERCIAL_COPY_V1.md) · [N-R05 測試對照及實際輸出](validation/n05-commercial-copy.md)。 |
| N-R06／N-06 | 選出值得開發的新模式。 | [格式探索紀錄](validation/n06-format-discovery.md)比較三個候選方向、現有契約相容性與最小可行變更。請求者於[2026-11-11 明確暫緩三者](https://github.com/bynanci/storytelling/issues/53#issuecomment-6792555714)，並在後續[2026-11-12 決定](https://github.com/bynanci/storytelling/issues/53#issuecomment-6812213432)只為 N-10 選擇影片對照；沒有任務試用或耗時數據。 |
| N-R07／N-07 | 依實際 native 工作流證據決定繼續、縮小或停止。 | [N-07 處置](validation/n07-pilot.zh-TW.md)記錄外部流程五份產物的實際 Stop／不發布：0/5 主要完成、5/5 重大 U01 錯誤。固定 ce73836／ReportV1 native 驗收仍未證實，結果待真人證據。保留準備快照、原始量測保護與 helper／packet 測試；未來評估和 G5 發布另案決定。 |

N-R07 後續準備：[原生 v3](validation/n07-native-v3.zh-TW.md)補充執行檔來源、配對資格與私人紀錄流程。既有 helper／packet 測試僅驗證工程準備；真人驗收仍待真人證據。[N07-REC01 驗證](validation/n07-recorder.md)對照並行、逾時、原始 bytes、復原及正常入口測試；協議宣告及附件不代表身分驗證或真人評分。

N-R02 的資料契約與 N-01 的試用條件已固定。新增觀察可以補充證據。變更契約或試用條件時，須另行記錄決定。

研究、規則與技能流程的對照請見[研究設計](research/README.zh-TW.md)。P01–P11/S01、ST-R01–ST-R14、W1–W6 連結到既有 N 需求；這些是編輯指引與評估問題，不增加 V1 欄位或已驗收需求。

<a id="skill-distribution"></a>

## Skill 散布

**SK-D01／#113 原始碼。** [離線測試](../scripts/test_skill_distribution.py)須確認 Codex 使用相對連結、連到同一個目錄，並找到中英文指引。Windows 把連結存成文字檔時，不能算通過。[檢查步驟](PLATFORMS.zh-TW.md#source-checkout)

**SK-R01／SK-D01**　使用者可從 GitHub 安裝 Skill，也可用 npm 安裝後啟用。兩種方式須提供相同的指引、參考文件、輔助程式與授權。[散布測試](../scripts/test_skill_distribution.py)會打包實際檔案，在全新專案安裝後逐檔比對。[安裝與更新](PLATFORMS.zh-TW.md)

**SK-D01／#113**　[複製模式的更新、還原與移除](validation/sk-d01-copy-lifecycle.zh-TW.md)須區分套件依賴和兩個代理程式目錄。以 [Skills CLI 測試](../scripts/test_skills_cli.sh)比對內容、鎖定檔及專案筆記。

**M4-R03.5／SK-R01 · 先給一個起點。** [預設提示](../skills/storytelling/agents/openai.yaml)只要求一份簡短口述大綱。作者明確要求的形式、比較和發想仍須保留。唯讀交接有待辦時先提示一件事，沒有待辦時省略建議。保留完整清單、診斷、精確時間、分享限制與結束碼。[測試紀錄](validation/m4-03-handoff.md#one-starting-point)

**SK-R01／SK-D01 · 用讀者習慣的繁體中文寫稿。** 英文和繁中入口都要能找到[繁中寫作範例](../skills/storytelling/references/writing-zh-tw.zh-TW.md)。請先看對方的用語、讀者和刊登場合，再決定稱呼、句子長短和資訊順序。改寫後核對引語、數量、因果和限定條件。[散布測試](../scripts/test_skill_distribution.py)檢查安裝內容和導覽連結。文字讀起來順不順，仍須看實際稿件。

**M4-R02.6／M4-R03.4–5** 的[版本交接檢查](validation/m4-client-handoff.zh-TW.md)要求保留原檔和 SDK 診斷，對無效輸入不判定審查是否仍適用，並提示安全的下一步。

**M4-R03.4–5／#109** 交接時若軟體版本號相同但建置識別碼不同，須指出變更欄位。若缺少必要功能，保留原始錯誤，不判定審查是否適用。詳見[換機檢查](validation/m4-client-handoff.zh-TW.md#換機檢查)。

<a id="evidence-levels"></a>

## 驗證能證明什麼

| 驗證方式 | 可支持的結論 |
| --- | --- |
| 解析資料 | 工具能讀取輸入結構。 |
| 驗證宣告 | 資料內的引用、順序或限制符合契約。 |
| 驗證來源 | 實際提供的位元組符合預期值。 |
| 讀回或播放 | 指定平台確實產出可讀或可播放的檔案。 |
| 作者驗收 | 實際參與的作者確認作品符合其用途。 |

M0、M1-01 與限定範圍的 M2-01 稽核只支援前兩項。

<a id="multimodal-authoring-and-follow-up-requirements"></a>

## 多模態需求

[樣板](../skills/storytelling/references/multimodal-templates.zh-TW.md)與[工作坊範例](../skills/storytelling/references/workshop-demo.zh-TW.md)可直接試用。下列工作各有獨立的驗收結果。

| 需求／任務 | 可觀察的結果 |
| --- | --- |
| N-R08／[N-08](https://github.com/bynanci/storytelling/issues/65) | 以同一份合成素材比較兩種開場。綁定敘事文件 revision 的 `NarrativeStyleProfileV1` CLI 檢查口述變體 beat 順序。有效規則可通過；同一變體的循環會列出規則 ID；順序違反、舊 revision 和未知版本均回傳穩定診斷。[N-08 驗證紀錄](validation/n08-style-profile.md)列出重跑測試及成對案例。兩次官方表單閱讀依維護者證言完成定性門檻；皆為 A→B，隨機方法未記錄，私人逐字答案及裝置未獨立稽核。紀錄保留意外補充回覆與揭露限制；檢查器不宣稱評價美感或代表作者核准。 |
| N-R09／[N-09](https://github.com/bynanci/storytelling/issues/66) | `render-cue-sheet` 輸出綁定口述 `NarrativeDocumentV1` revision 的獨立封閉提示表。保留工作坊受眾、週六活動與帶一把傘的素材；旁白標為待錄、停頓標示估時，`taps.wav` 標為已宣告音效。允許跨軌疊音與半開區間首尾相接；拒絕互斥軌衝突、反向區間、重複 ID 與未知版本。保存輸出與結束碼，證明逐位元一致重播，並維持 `NarrativeDocumentV1` 不變。[規格](narrative/NARRATIVE_CUE_SHEET_V1.zh-TW.md) · [N-09 驗證紀錄](validation/n09-cue-sheet.zh-TW.md)。 |
| N-R10／[N-10](https://github.com/bynanci/storytelling/issues/67) | 請求者選擇僅限影片、唯讀的 `NarrativeVideoCoverageV1`：選兩個故事單元，一個宣告有影片、一個沒有素材，保留缺件為 unresolved 並阻擋可進入規劃／匯出狀態。[ADR 0010、schema 與成對 fixture](validation/n10-resume-gate.zh-TW.md) 已由 PR #93 接受 G2。有界驗證器與 `render-video-coverage` CLI 已在 PR #97 合併；[run #376](https://github.com/bynanci/storytelling/actions/runs/43148901399) 的 exact-head hosted CI 六項全過。N10-05 限定證據已完成：Codex 重播附件 JSON；維護者提供合併後作者自我操作 session（145 秒、先前已有接觸、無隨機化或獨立觀察者）；Codex 探測提供的合成 MP4。此 session 為定性證據，不是獨立使用者研究。操作紀錄保留作者原話、使用摩擦與限制。V1 不讀取媒體位元組，也不驗證目錄聲明；G5 發布另行決定。 |
| N-R10 · 選取成本 | 線性掃描維持原始列序及首錯。[回歸與重播](validation/n10-coverage-selection.md)涵蓋 `ordered_selection_visits_each_variant_reference_once` 和 `full_and_sparse_coverage_keep_order_and_first_error_at_the_limit`。 |
| N-R10-06A／[N10-06A #129](https://github.com/bynanci/storytelling/issues/129) | 作者輸入精確十進位秒數或明確固定 fps 的影格邊界，轉為既有 V1 可驗證的 canonical reduced u64 有理數。[ADR 0012](adr/0012-draft-exact-video-range-input.md)與[驗收向量](../tests/fixtures/n10-06a-draft/README.md)的 draft-only G2 已於候選 `f148b6d1ad0883725c0dbe5fec601f6178f5dfdf` 接受，見[請求者原決定](validation/n10-06a-g2-decision.md)。聚焦 A 的 G3 與自動化 G4 已於實作 head 59516f2 驗證；目前 head 仍須審查與 CI，[RED／GREEN 與本機收據](validation/n10-06a-exact-input.md)已保留，最終 head CI 於 PR #130 追蹤。既有 V1／21 診斷碼維持獨立接受狀態；穩定 SDK（#107）、作者／媒體／宿主驗收、B/C/D、發布另有門檻；工程合併已獲後續授權，仍須目前 head 審查與 CI。[gate 紀錄](validation/n10-06a-gates.md)。 [跨客戶端檢查](validation/n10-openfilm-handoff.zh-TW.md)包含 #109 的 [distinguishes_document_scope_before_reusing_unit_numbers](../examples/consumer-sdk-v1/tests/handoff.rs)，相同編號無法建立獨立文件間的對應。 |
| N-R10-06A 輸出上限 | `--emit-v1` 成功輸出的完整位元組包含可能的換行，須符合 V1 輸入上限。[邊界與權威驗證](validation/n10-authority-replay.md)涵蓋 `emitted_v1_replays_at_the_inclusive_byte_limit` 和 `replay_draft_and_v1_authority_for_all_preflight_cases`。 |
| N-R11／[N-11](https://github.com/bynanci/storytelling/issues/68) | `render-handoff` 透過原有 N-04 修訂簿對照文字、圖像與聲音部分。[規格](narrative/NARRATIVE_HANDOFF_MANIFEST_V1.zh-TW.md)、[案例](../tests/fixtures/narrative-handoff-v1/README.md)及[證據](validation/n11-handoff.md)涵蓋事先固定的日期影響集合、遺失與過期引用、專屬提案外溢、完整對照、描述來源、來源未變及一致重播。語意另由作者檢視。 |
| N-R12／[N-12](https://github.com/bynanci/storytelling/issues/69) | [Inkscape 可行性試驗](validation/n12-inkscape-png.zh-TW.md)以同一請求與 S2 交付真正 PNG、完整解碼及視覺讀回，再受控隱藏匯出入口交付構圖說明。保存來源前後身分與命令／退出碼。正式 adapter 的縮小採用建議待維護者決定。 |

## Gemini R1技能評估紀錄（SK-EVAL-R1）

[40案模型評分報告與視覺化](research/evaluations/2026-11-13-gemini-r1/README.zh-TW.md)保存原始數值、來源勘誤與宣告分組限制。這是W4/W6的診斷觀察，不新增已驗收需求、真人結果或完成的技能改善。
沿用[#115](https://github.com/bynanci/storytelling/issues/115)總追蹤。**SK-E01／#118** 將 W6／ST-R12–ST-R13 對應到[離線紀錄、盲測／分派 Schema 與 fixture](research/evaluations/sk-e01/README.zh-TW.md)。**SK-E02／#119** 將 W1／W4／W5 與 ST-R01／ST-R02／ST-R09／ST-R10 對應到[評估專用證據計畫、裁定及勘誤契約](research/evaluations/sk-e02/README.zh-TW.md)，由 `scripts/test_sk_e02_contract.py` 檢查；它凍結證據模式、產生前主張、W4 狀態、範圍／原文差異欄位及 C13／C28 勘誤，不修改 R1。**SK-E03／#120** 將 W1／W4／W5 與 ST-R01／ST-R02／ST-R05／ST-R09／ST-R10 對應到四個中英合成指令遵循案例與開發演練輸出；服務修訂未公開，演練不是效益結果。**SK-E04／#121** 將 W6／ST-R12–ST-R13 對應到[反序協定、錨點 rubric 與配對描述分析](research/evaluations/sk-e04/README.zh-TW.md)，由 `scripts/test_sk_e04_order_analysis.py` 檢查；R1 原始重評仍因精確輸入與評審設定缺失而受阻。這些評估工具不新增 Rust／CLI Schema，也不改寫歷史分數。

**SK-E05／#122** 要先訂好評測方法，再用事先沒看過的案例檢驗修改指令的效果。W6／ST-R12–ST-R14 的[排程比對](research/evaluations/sk-e05/README.zh-TW.md)須用事先留存的摘要核對清單，逐案檢查輸入資料和每次排定的評分。失敗或未執行的評分都要計入分母。模型資料、配對編號和送出評分請求時的工作階段編號不可只填空白。填妥的編號須逐字比對。工具不會啟動新一輪評測。既有 N/M 驗收、#54 處置及 #112 真人證據門檻維持各自範圍。

**SK-E04／#121 輸入邊界**追溯至 `scripts/test_sk_e04_order_analysis.py` 的真實 API／CLI 回歸及[驗證紀錄](validation/sk-e04-input-boundary.zh-TW.md)：巢狀重複欄位、非有限常數、無效 UTF-8／辨識欄位型別，以及全紀錄 artifact ID／雜湊一致性。相同 ID／相同雜湊可重複；合法 v1／v2 成功報告位元組維持一致。僅驗證宣告，不認證證據儲存區位元組或研究資格；#121／#122 門檻維持。

**SK-E06／#115** 將 W1／W3／W4／W5／W6 與 ST-R01／ST-R02／ST-R03／ST-R07–ST-R14 對應到五種[對抗參考案例與空白手動表單](research/evaluations/sk-e06/README.zh-TW.md)。`scripts/test_sk_e06_packet.py` 檢查原資料包；`scripts/sk_e06_f01_followup.py` 與 `scripts/test_sk_e06_f01_followup.py` 只驗證追加的 F01 案例資料、中英逐稿來源對照、strict JSON 與原始證據／評閱 blob 雜湊，均不評分模型回答。[版本化 F01 建議](research/evaluations/sk-e06-f01-followup-v1/README.zh-TW.md)保留 B-only 字面偏離，同時將判準適用性與維護者裁定留待處理；後續案例尚未執行。沒有修改 Skill 規則、Rust／CLI 或 R1。真人／Host、#121／#122、品質及效益門檻各自獨立。

**SK-E06／#115 封存重現**要求保留清單本身及其列出的原始位元組。用 `scripts/test_sk_e06_packet.py` 的 `test_retained_files_match_the_original_capture_manifest` 核對 32 個長度與 SHA-256。[範圍與對照表](validation/sk-e06-capture-integrity.zh-TW.md)將資料完整性、指令遵循與真人成效分開。

**SK-E06-F02／#115 layout 維護**將來源／快照重用與工具證據分離（ST-R01／ST-R10／ST-R11／ST-R14）對照至[離線預檢紀錄](validation/sk-e06-layout-preflight.md)、scripts/sk_e06_layout.py 與 27 項正常入口／反例測試。既有前瞻 v2 記錄、ZIP 與原始五份回答位元組不變。有上限的解壓長度／CRC、完整宣告成員／雜湊、安全讀取及串流行內連結 multiset 僅建立快照一致性；dispatch／來源 commit 成員資格／真人／Host 驗收維持 false 或各自待決。

## 已接受的唯讀 Consumer Facade（M4-R01）

| 需求／任務 | 提議要求與證據狀態 |
| --- | --- |
| M4-R01／[M4-01 #107](https://github.com/bynanci/storytelling/issues/107) | **八入口唯讀 Rust V1 範圍已接受並結案。**[G2](validation/m4-01-sdk-g2-decision.md)後依使用者後續請求完成[逐條驗收](validation/sdk-acceptance-2026-11-17.zh-TW.md)，PR #149／`9d15382` 合併前後各九項檢查成功。SDK-G01–G10 實際覆蓋 CLI／SDK 等價、原 serializer、bytes／digest、bounds／versions／順序、ownership／並行及 opaque／無執行 compile 檢查。原 backend／契約不變；#108 transport 與 #103–#106、真人／Host／G5 各有獨立門檻。 |
| M4-R01 範例輸入 | 限制讀取長度，保留傳入 SDK 的原始位元組。[獨立範例測試](../examples/consumer-sdk-v1/src/main.rs)確認額外一個位元組，[程序回歸](../scripts/test_cli_file_input.py)核對上限輸出及非一般檔案拒絕。 |

## 唯讀交接原型 · M4-R03／[#109](https://github.com/bynanci/storytelling/issues/109)

**M4-R03.5 · 同一個鏡頭用兩次。** 在同一份通過檢查的對照表裡，若素材編號、版本、起點和終點都相同，須在後面的段落標出最早使用這段素材的段落。時間須精確比對。中英文和分享版都要顯示[提示](../examples/consumer-sdk-v1/HANDOFF.zh-TW.md#replay)，並保留 SDK 診斷、能否排鏡頭的判定、缺畫面的段落數和原有的處理順序。詳見[測試紀錄](validation/m4-03-handoff.md#replay)。

**M4-R03.5 · 片長差多少。** 待辦清單須寫清楚[比目標多了幾秒或還差幾秒](../examples/consumer-sdk-v1/HANDOFF.zh-TW.md#duration-gap)。若要先確認片長，建議裡還要列出這一版有多長、目標是幾秒。保留完整的分數、鏡頭選擇、處理順序與結束碼。片長剛好或未設定目標時，不列這項待辦。詳見[測試紀錄](validation/m4-03-handoff.md#duration-gap)。

**M4-R03.5 · [核對來源](../examples/consumer-sdk-v1/HANDOFF.zh-TW.md#source-check)。** 分開列出當時受影響的版本和現在還要核對的來源。保留來源標記和作者當時的決定，標明稿件引用哪一版、來源後來改到哪一版，無須引述原文。審查時若讀不到檔案，繁中提示要說明是哪個選項後面的第幾個檔案，以及該放哪種資料。不可顯示路徑或推斷審查結果。

**M4-R03.5 · 決定補拍前先查選片結果。** 必要段落還缺畫面時，請剪輯師先確認有沒有選好代表鏡頭。即使其他段落重複用到同一個鏡頭，也要指出哪一段還缺畫面。畫面都選好了就不該提示補拍。[兩種讀取方式](validation/n10-openfilm-handoff.zh-TW.md#repeated-shot)要用同一份輸入，保留所有對照紀錄、第一個缺畫面的段落和原始診斷訊息。

**M4-R03.2/5 · [選鏡衝突](../examples/consumer-sdk-v1/HANDOFF.zh-TW.md#shot-conflicts)。** 繁中提示須指出第一筆衝突涉及哪些素材。分清楚編號不在清單裡、同時必選又排除，以及鏡頭順序互相矛盾三種情況。保留每筆診斷的代碼、素材編號、欄位位置和原始順序。其他段落缺畫面時仍要提醒。選鏡條件有衝突時回傳結束碼 1，不得替使用者改選。

**M4-R03.5 · 繁中交接提示。** [交接工具](../examples/consumer-sdk-v1/HANDOFF.zh-TW.md#draft-handoff)須分清楚檔案讀不進來、還沒選鏡頭、審查已過期，以及尚未取得剪輯授權等情況。版本欄位不合格式時，只能提示如何取得 V1 檔案。不得假定收到的是草稿、替使用者轉檔，或改寫 SDK 診斷。[測試](../examples/consumer-sdk-v1/tests/handoff.rs)須保留兩種幀率的精確剪點和未選的鏡頭。

[ADR 0015](adr/0015-read-only-handoff.md) 定義[命令入口](../examples/consumer-sdk-v1/src/bin/storytelling-handoff/main.rs)。M4-R03.1–4 要求分開顯示來源、修訂影響、素材缺漏與規劃結果，審查時保留原始回應，說明執行限制並保護檔案路徑。M4-R03.5 的[獨立歷史示範](validation/m4-03-handoff.md#historical-walkthroughs)涵蓋匯入成功、回覆遺失與後續回讀。另區分 [RO-01–07 程序測試](../examples/consumer-sdk-v1/tests/handoff.rs)和獨立作者觀察。詳見[驗證紀錄與待補證據](validation/m4-03-handoff.md)。[兩位剪輯師的演練](validation/m4-03-handoff.md#two-editors)分開顯示遭拒的新請求及結果不明的原始嘗試。

## 選用的唯讀工具設計 · M4-R04／[#110](https://github.com/bynanci/storytelling/issues/110)

[ADR 0016](adr/0016-readonly-tool-selection.md)與[提案](proposals/m4-04-readonly-tools/README.zh-TW.md)列出 M4-R04.1–5 的格式、選取隔離、來源識別、回覆上限與失效條件。[離線檢查與六個情境](validation/m4-04-tool-design.md)驗證格式。M4-R04.2–4 的 Node 測試要逐欄核對每個範例的提問和回覆。即使正確指出審查已過期，若附上另一版的查核紀錄、換了操作、新增欄位或更動授權狀態，這筆回覆仍須判為錯誤。工具如何運作、工作階段如何管理，須另經 G2 審查才能實作。

## 評估診斷維護

**SK-EVAL-R1 算術診斷**將 W4／W5／W6 追溯至[獨立精確報告](research/evaluations/r1-robustness/README.zh-TW.md)、`scripts/r1_robustness.py` 與 `scripts/test_r1_robustness.py` 的十項回歸。分析單位仍為四十個目的性案例；560 個相關評分與列舉分組不增加參與者。條件界限不是信賴區間或分組來源證明，#121／#122 保留原證據門檻。

## 敘事交接維護

**N-R11 查找維護**追溯至 `crates/storytelling-cli/tests/handoff.rs` 三項真正 CLI 的行為刻畫／變形測試、九項配對工具回歸及[凍結合成流程與結果](validation/n11-handoff-index-performance.zh-TW.md)。綁定草稿／當前版本、宣告順序、變體外引用拒絕及第一錯誤語意不變；程序改善不代表真人／Host 驗收。

**N-R10-06A 研究準備**追溯至[合成圓桌及原生重播](validation/n10-06a-roundtable-2026-11-17.zh-TW.md)、`examples/evaluation/n10-06a-rehearsal/` 的八項驗收與四項真正入口擷取測試。原始輸出、輸入不變、錯誤身分及禁止覆寫屬機器證據；四個視角是同一 agent 的編寫模擬。獨立的作者卡提案及空白五欄表在真實資料可得時保留同意／接觸／原話／時間。真人仍為零，#129 獨立作者要求及 B/C/D 門檻保持待辦。

**M3-JL01–05 日誌完整性。** 不同操作身分的租約不能解除未知結果的重試限制，同一租約重送相同回執不得新增紀錄。遇到身分不一致的資料列或已有結構的未標記資料庫時拒絕操作。見[租約測試](validation/m3-02-intent-bound-leases.md)與[資料庫初始化案例](validation/m3-02-empty-schema-guard.md)。

**M3-JL02／JL04／JL06 歷史收據重送**追溯至[修正紀錄](validation/m3-02-historical-readback.zh-TW.md)與 `crates/storytelling-journal/tests/journal.rs` 四項新測試：跨重啟仍阻擋舊 NotApplied、八種後續狀態、預算及 operation／attempt／lease 隔離。重送證據不能覆蓋新讀回、消耗預算或略過 context 檢查；日誌仍信任 caller 證據，不提供 Host／authority 驗收。

**M3-JL02／JL04／JL06 回覆重送**須找到[相符的回覆事件](validation/m3-02-response-replay.zh-TW.md)，保留之後的回讀狀態、歷史與額度。只有回讀紀錄時不得視為已收過回覆。

**合成情境驗證／N-R10-06A oracle 完整性**追溯至[六角色紀錄](validation/subagent-scenarios-2026-11-17.zh-TW.md)及[精確／型別敏感 oracle](validation/n10-06a-replay-oracle-2026-11-17.zh-TW.md)。八個必要原生方法涵蓋 22 種輸出故障；preview／emit／V1 一致性須區分布林、整數與浮點型別。原始診斷／輸出及 PR145 資料不改寫；代理回覆、48 格矩陣與 source／log 對照僅供有限測試假設及追溯，不當真人成效或所有情境覆蓋，未檢視及受阻工作明列。

## 粗剪試用設計 · M5-02／#112

[試用人數填錯](validation/m5-02-rough-cut-beta-v1.zh-TW.md#invalid-tallies)時，判定流程須把這項人數視為未知。人數只能填 0 到 5 的整數，是否重複發生、追蹤是否結束都須明確填寫布林值。即使追蹤資料有誤，已確認要停止或調查的事件仍須優先處理。

[規程提案](validation/m5-02-rough-cut-beta-v1.zh-TW.md)保留各評分者的原始紀錄，每個結果只計一次。[判準測試](../examples/evaluation/m5-02-rough-cut-beta-v1/test_decision_rules.py)區分未知、實測零、事故審查和建議的優先順序。回訪另核對實際使用的素材包、場次起訖、建置及復原證據，並保留原計畫。試用仍待凍結規程及驗收 M3、#109 和 #111。
