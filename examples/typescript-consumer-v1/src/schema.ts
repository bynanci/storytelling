// SPDX-License-Identifier: MIT
import { insist } from './strict.js';
import type { DomainOperationV1 } from './views.js';

export type Operation = DomainOperationV1 | 'describe';
export const operations = [
  'validate_plan',
  'render_narrative',
  'track_revisions',
  'query_impact',
  'video_coverage',
  'plan_story',
  'prepare_story_review',
  'check_story_review',
] as const;
export const views = {
  describe: 'capabilities_v1',
  validate_plan: 'plan_validation_v1',
  render_narrative: 'narrative_projection_v1',
  track_revisions: 'revision_report_v1',
  query_impact: 'revision_event_v1',
  video_coverage: 'video_coverage_v1',
  plan_story: 'planned_story_v1',
  prepare_story_review: 'prepared_story_review_v1',
  check_story_review: 'review_freshness_v1',
} as const;
export const limits = {
  header_bytes: 16384,
  request_frame_bytes: 16777216,
  response_frame_bytes: 67108864,
  stderr_bytes: 65536,
} as const;
export const roles: Record<Operation, readonly string[]> = {
  describe: [],
  validate_plan: ['document'],
  render_narrative: ['document'],
  track_revisions: ['ledger'],
  query_impact: ['ledger'],
  video_coverage: ['coverage'],
  plan_story: ['request'],
  prepare_story_review: ['proposal', 'snapshot', 'context'],
  check_story_review: ['bundle', 'proposal', 'snapshot', 'context'],
};
export type Obj = Record<string, unknown>;
export function object(v: unknown): v is Obj {
  return typeof v === 'object' && v !== null && !Array.isArray(v);
}
export function exact(v: unknown, fields: string[]): asserts v is Obj {
  insist(
    object(v) &&
      Object.keys(v).length === fields.length &&
      fields.every((k) => Object.hasOwn(v, k)),
  );
}
type Rule = (v: unknown) => boolean;
const str: Rule = (v) => typeof v === 'string';
const bool: Rule = (v) => typeof v === 'boolean';
const count: Rule = (v) => typeof v === 'number' && Number.isSafeInteger(v) && v >= 0;
const u32: Rule = (v) => count(v) && Number(v) <= 4294967295;
const i32: Rule = (v) =>
  typeof v === 'number' && Number.isInteger(v) && v >= -2147483648 && v <= 2147483647;
const sha: Rule = (v) => typeof v === 'string' && v.length === 64 && /^[0-9a-f]+$/u.test(v);
const one: Rule = (v) => v === 1;
const off: Rule = (v) => v === false;
const choice =
  (...values: string[]): Rule =>
  (v) =>
    typeof v === 'string' && values.includes(v);
const list =
  (item: Rule): Rule =>
  (v) =>
    Array.isArray(v) && v.every(item);
const strings = list(str);
const same =
  (items: readonly string[]): Rule =>
  (v) =>
    Array.isArray(v) && v.length === items.length && items.every((s, i) => s === v[i]);
function record(required: Record<string, Rule>, optional: Record<string, Rule> = {}): Rule {
  const fields = { ...required, ...optional };
  return (v) =>
    object(v) &&
    Object.keys(required).every((k) => Object.hasOwn(v, k)) &&
    Object.keys(v).every((k) => Object.hasOwn(fields, k) && fields[k]!(v[k]));
}
const time = record({ numerator: str, denominator: str });
const range = record({ start: time, end: time });
const unit = record({ unit_id: str, revision: u32 });
const origin = choice('supplied_observation', 'author_interpretation', 'creative_proposal');
const tag = record({ unit_id: str, revision: u32, origin });
const spoken = record({
  kind: choice('spoken_outline'),
  id: str,
  name: str,
  beats: list(record({ id: str, source: tag, text: str })),
});
const illustration = record({
  kind: choice('single_illustration'),
  id: str,
  name: str,
  sources: list(tag),
  brief: str,
});
const narrative = record({
  schema_version: one,
  document_id: str,
  document_revision: u32,
  purpose: str,
  audience: str,
  variants: list((v) => spoken(v) || illustration(v)),
});
const event = record(
  {
    id: str,
    kind: choice('assistant_suggestion', 'author_decision', 'source_revision', 'variant_review'),
    affected_variants: strings,
  },
  { unit_id: str, from_revision: u32, to_revision: u32, variant_id: str },
);
const revisions = record({
  document_id: str,
  events: list(event),
  source_history: list(
    record({ unit_id: str, revision: u32, origin, text: str, based_on: list(unit) }),
  ),
  variant_history: list(
    record({
      variant_id: str,
      revision: u32,
      kind: choice('spoken_outline', 'single_illustration'),
      name: str,
      source_refs: list(unit),
      content: str,
    }),
  ),
  suggestions: list(record({ id: str, variant_id: str, proposal_ref: unit, text: str })),
  author_decisions: list(
    record({
      id: str,
      variant_id: str,
      proposal_ref: unit,
      decision: choice('accepted', 'edited', 'declined'),
      variant_revision: u32,
    }),
  ),
  current_variants: list(
    record({
      variant_id: str,
      revision: u32,
      status: choice('current', 'needs_review'),
      stale_source_refs: list(unit),
      source_refs: list(unit),
      content: str,
    }),
  ),
});
const mapped = record({
  unit_ref: unit,
  status: choice('mapped'),
  asset_ref: record({ asset_id: str, revision: u32 }),
  source_range: range,
});
const missing = record({ unit_ref: unit, status: choice('unresolved'), reason: str });
const coverage = record({
  schema_version: one,
  profile: choice('storytelling.narrative-video-coverage.v1'),
  coverage_id: str,
  narrative_ref: record({ document_id: str, document_revision: u32, variant_id: str }),
  asset_catalog_ref: record({ catalog_id: str, revision: u32 }),
  selected_unit_refs: list(unit),
  mappings: list((v) => mapped(v) || missing(v)),
  ready_for_planning: bool,
  diagnostics: list(record({ code: str, path: str })),
});
const asset = record({ asset_id: str, origins: strings });
const brief = record({
  schema_version: one,
  brief_id: str,
  intent: str,
  scope: str,
  executable: off,
  selection_planned: bool,
  duration_analysis: str,
  consistent: bool,
  manual_selected_asset_ids: strings,
  required_assets: list(asset),
  excluded_assets: list(asset),
  precedence_edges: list(record({ before: str, after: str, origins: strings })),
  preferences: record({ preferred_asset_ids: strings }, { target_duration: time }),
  conflicts: list(
    record({
      kind: choice('unknown-asset', 'required-excluded', 'order-cycle'),
      path: str,
      asset_ids: strings,
    }),
  ),
  warnings: list(
    record({
      kind: choice('unknown-preferred-asset', 'excluded-preference'),
      path: str,
      asset_ids: strings,
    }),
  ),
});
const plan = record({
  schema_version: one,
  plan_id: str,
  assets: list(record({ id: str, content_hash: str, duration: time })),
  shots: list(record({ id: str, asset_id: str, source_range: range })),
});
const planning = record({
  schema_version: one,
  profile: choice('storytelling.fixed-window-planner.v1'),
  scope: choice('declared-fixed-window-plan-only'),
  executable: off,
  source_verified: off,
  host_verified: off,
  selection_planned: bool,
  duration_analysis: str,
  content_clock_rate: str,
  total_duration: time,
  target_status: choice('not-requested', 'met', 'below', 'above'),
  brief_audit: brief,
  plan,
  selections: list(
    record({
      asset_id: str,
      shot_id: str,
      required: bool,
      declared_score: i32,
      timeline_start: time,
      duration: time,
      reason_paths: strings,
    }),
  ),
  skipped_candidates: list(
    record({
      asset_id: str,
      path: str,
      reason: choice('excluded', 'not-needed', 'shot-limit', 'duration-limit'),
    }),
  ),
});
const flags = { executable: off, approval_granted: off, source_verified: off, host_verified: off };
const review = record({
  schema_version: one,
  scope: str,
  binding_sha256: sha,
  identity: record({
    composition_sha256: sha,
    plan_sha256: sha,
    artifact_sha256: sha,
    report_sha256: sha,
    compiler_version: str,
    profile_id: choice('storytelling.planner-otio-visual-ticks.v1'),
    context_sha256: sha,
    context_fields: record({
      project_id: sha,
      target_revision: sha,
      host_id: sha,
      host_version: sha,
      host_profile_id: sha,
      host_binary_sha256: sha,
      host_declared_capabilities: sha,
      loss_choices: sha,
    }),
  }),
  ...flags,
});
const freshness = record({
  schema_version: one,
  scope: choice('declared-planner-otio-review-only'),
  current: bool,
  stale_fields: strings,
  ...flags,
});
const capabilities = record({
  wire_version: one,
  facade_version: one,
  package_version: str,
  operations: same(operations),
  views: same(Object.values(views)),
  limits: record(
    Object.fromEntries(Object.entries(limits).map(([k, v]) => [k, (n: unknown) => n === v])),
  ),
});
export const checks: Record<Operation, Rule> = {
  describe: capabilities,
  validate_plan: record({
    schema_version: one,
    plan_id: str,
    assets: count,
    shots: count,
    scope: choice('declared-metadata-only'),
  }),
  render_narrative: narrative,
  track_revisions: revisions,
  query_impact: event,
  video_coverage: coverage,
  plan_story: planning,
  prepare_story_review: review,
  check_story_review: freshness,
};
