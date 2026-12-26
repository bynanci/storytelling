// SPDX-License-Identifier: MIT
//! Test-only direct-SDK timing and complete value oracle for the Node example.
//! No wire dispatch, editor, PATH lookup, supplied filename or media access.
#[path = "../src/readonly_transport/narrative.rs"]
mod narrative;
use serde::Serialize;
use std::{hint::black_box, time::Instant};
use storytelling_engine::consumer_v1 as sdk;

const PLAN: &[u8] = include_bytes!("../../../examples/minimal-plan.json");
const STORY: &[u8] =
    include_bytes!("../../../tests/fixtures/narrative-v1/n03-author-reviewed-v1.json");
const LEDGER: &[u8] =
    include_bytes!("../../../tests/fixtures/narrative-v1/n04-revision-history-v1.json");
const COVERAGE: &[u8] =
    include_bytes!("../../../tests/fixtures/narrative-video-coverage-v1/valid-unresolved.json");
const PLANNER: &[u8] = include_bytes!("../../../tests/fixtures/planner-v1/valid.json");
const PROPOSAL: &[u8] =
    include_bytes!("../../../tests/fixtures/consumer-sdk-v1/proposal-response.json");
const SNAPSHOT: &[u8] =
    include_bytes!("../../../tests/fixtures/openfilm/finite-v1/video-trim.json");
const CONTEXT: &[u8] = include_bytes!("../../../tests/fixtures/story-review-v1/context.json");
const BUNDLE: &[u8] =
    include_bytes!("../../../docs/validation/m4-01-readonly-sdk/baseline-bundle.stdout");

#[derive(Serialize)]
struct Observation<T: Serialize> {
    elapsed_ns: u128,
    value: T,
}
fn emit<T: Serialize>(elapsed_ns: u128, value: T) {
    println!(
        "{}",
        serde_json::to_string(&Observation { elapsed_ns, value }).unwrap()
    );
}
fn main() {
    let op = std::env::args().nth(1).unwrap();
    let start = Instant::now();
    macro_rules! direct {
        ($call:expr) => {{
            let value = black_box($call.unwrap());
            let ns = start.elapsed().as_nanos();
            emit(ns, value);
        }};
    }
    match op.as_str() {
        "validate_plan" => direct!(sdk::validate_plan(PLAN)),
        "render_narrative" => {
            let value = black_box(sdk::render_narrative(STORY).unwrap());
            let ns = start.elapsed().as_nanos();
            emit(ns, narrative::Narrative::from(&value))
        }
        "track_revisions" => direct!(sdk::track_revisions(LEDGER)),
        "query_impact" => direct!(sdk::query_impact(LEDGER, "shared-observation-change")),
        "video_coverage" => direct!(sdk::video_coverage(COVERAGE)),
        "plan_story" => direct!(sdk::plan_story(PLANNER)),
        "prepare_story_review" => {
            let value = black_box(sdk::prepare_story_review(PROPOSAL, SNAPSHOT, CONTEXT).unwrap());
            let ns = start.elapsed().as_nanos();
            emit(ns, value.record())
        }
        "check_story_review" => direct!(sdk::check_story_review(
            BUNDLE.strip_suffix(b"\n").unwrap(),
            PROPOSAL,
            SNAPSHOT,
            CONTEXT
        )),
        _ => std::process::exit(2),
    }
}
