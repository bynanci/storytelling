// SPDX-License-Identifier: MIT
//! One request, one bounded response. Keep every source buffer out of argv.
mod input;
mod narrative;
mod output;
use input::Request;
use output::{Response, encode};
use serde::Serialize;
use std::{
    io::{self, Write},
    process::ExitCode,
};
use storytelling_engine::consumer_v1 as sdk;

const PROTOCOL: &str = "storytelling.readonly";
const HEADER: usize = 16_384;
const REQUEST: usize = 16_777_216;
const RESPONSE: usize = 67_108_864;
const OPERATIONS: &[(&str, &[&str], &str)] = &[
    ("describe", &[], "capabilities_v1"),
    ("validate_plan", &["document"], "plan_validation_v1"),
    ("render_narrative", &["document"], "narrative_projection_v1"),
    ("track_revisions", &["ledger"], "revision_report_v1"),
    ("query_impact", &["ledger"], "revision_event_v1"),
    ("video_coverage", &["coverage"], "video_coverage_v1"),
    ("plan_story", &["request"], "planned_story_v1"),
    (
        "prepare_story_review",
        &["proposal", "snapshot", "context"],
        "prepared_story_review_v1",
    ),
    (
        "check_story_review",
        &["bundle", "proposal", "snapshot", "context"],
        "review_freshness_v1",
    ),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fault {
    Frame,
    HeaderSize,
    InvalidHeader,
    Wire,
    Facade,
    Operation,
    Params,
    Buffers,
    InputLimit,
    OutputLimit,
    Encoding,
}
impl Fault {
    fn diagnostic(self) -> (&'static str, Option<&'static str>) {
        match self {
            Self::Frame => ("transport.invalid_frame", None),
            Self::HeaderSize => ("transport.header_too_large", None),
            Self::InvalidHeader => ("transport.invalid_header", None),
            Self::Wire => ("transport.unsupported_wire_version", Some("$.wire_version")),
            Self::Facade => (
                "transport.unsupported_facade_version",
                Some("$.facade_version"),
            ),
            Self::Operation => ("transport.unsupported_operation", Some("$.operation")),
            Self::Params => ("transport.invalid_header", Some("$.params")),
            Self::Buffers => ("transport.invalid_buffers", Some("$.buffers")),
            Self::InputLimit => ("transport.input_limit_exceeded", None),
            Self::OutputLimit => ("transport.output_limit_exceeded", None),
            Self::Encoding => ("transport.encoding_failed", None),
        }
    }
}

#[derive(Serialize)]
struct Limits {
    header_bytes: usize,
    request_frame_bytes: usize,
    response_frame_bytes: usize,
    stderr_bytes: usize,
}
#[derive(Serialize)]
struct Capabilities {
    wire_version: u32,
    facade_version: u32,
    package_version: &'static str,
    operations: Vec<&'static str>,
    views: Vec<&'static str>,
    limits: Limits,
}
fn capabilities() -> Capabilities {
    Capabilities {
        wire_version: 1,
        facade_version: 1,
        package_version: env!("CARGO_PKG_VERSION"),
        operations: OPERATIONS[1..].iter().map(|row| row.0).collect(),
        views: OPERATIONS.iter().map(|row| row.2).collect(),
        limits: Limits {
            header_bytes: HEADER,
            request_frame_bytes: REQUEST,
            response_frame_bytes: RESPONSE,
            stderr_bytes: 65_536,
        },
    }
}

fn dispatch(r: &Request) -> Result<Response, Fault> {
    macro_rules! call {
        ($result:expr) => {
            match $result {
                Ok(v) => v,
                Err(e) => {
                    return Response::domain(
                        e.code(),
                        e.path(),
                        e.source_details_json().map_err(|e| e.code()),
                    )
                }
            }
        };
    }
    let b = |n| r.get(n);
    match r.operation() {
        "describe" => Response::one(&capabilities()),
        "validate_plan" => Response::one(&call!(sdk::validate_plan(b(0)))),
        "render_narrative" => Response::one(&narrative::Narrative::from(&call!(
            sdk::render_narrative(b(0))
        ))),
        "track_revisions" => Response::one(&call!(sdk::track_revisions(b(0)))),
        "query_impact" => Response::one(&call!(sdk::query_impact(
            b(0),
            r.change.as_deref().ok_or(Fault::Encoding)?
        ))),
        "video_coverage" => Response::one(&call!(sdk::video_coverage(b(0)))),
        "plan_story" => {
            let planning = call!(sdk::plan_story(b(0)));
            let result = encode(&planning, RESPONSE)?;
            let prefix = br#"{"ok":true,"planning":"#;
            let length = prefix.len() + result.len() + 1;
            if result.len() + length > RESPONSE {
                return Err(Fault::OutputLimit);
            }
            let mut proposal = Vec::with_capacity(length);
            proposal.extend_from_slice(prefix);
            proposal.extend_from_slice(&result);
            proposal.push(b'}');
            Ok(Response::success(vec![
                ("result_json", result),
                ("proposal_response", proposal),
            ]))
        }
        "prepare_story_review" => {
            let prepared = call!(sdk::prepare_story_review(b(0), b(1), b(2)));
            Ok(Response::success(vec![
                ("record_json", encode(prepared.record(), RESPONSE)?),
                ("compiled_otio", prepared.compiled_otio().to_vec()),
                ("bundle_json", prepared.bundle_json().to_vec()),
            ]))
        }
        "check_story_review" => {
            Response::one(&call!(sdk::check_story_review(b(0), b(1), b(2), b(3))))
        }
        _ => Err(Fault::Encoding),
    }
}
fn process(input: impl io::Read) -> Result<Vec<u8>, Fault> {
    match input::read(input) {
        Err(e) => Response::fault(e).frame(None, RESPONSE),
        Ok(r) => dispatch(&r)
            .and_then(|v| v.frame(Some(&r), RESPONSE))
            .or_else(|e| Response::fault(e).frame(Some(&r), RESPONSE)),
    }
}
pub(super) fn run() -> ExitCode {
    let Ok(frame) = process(io::stdin().lock()) else {
        return ExitCode::from(3);
    };
    let mut out = io::stdout().lock();
    if out.write_all(&frame).and_then(|()| out.flush()).is_err() {
        return ExitCode::from(3);
    }
    ExitCode::SUCCESS
}
