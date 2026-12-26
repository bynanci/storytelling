// SPDX-License-Identifier: MIT
use crate::input::{DOCUMENT_LIMIT, read_file};
use crate::report::{Failure, Result};
use std::ffi::{OsStr, OsString};
use std::path::Path;

#[derive(Clone, Copy)]
pub enum Input<'a> {
    File(&'a Path),
    Sample(&'static [u8]),
}

impl Input<'_> {
    pub fn read(self, role: impl Into<String>, limit: u64) -> Result<Vec<u8>> {
        match self {
            Self::File(path) => read_file(path, limit).map_err(|_| Failure::Read(role.into())),
            Self::Sample(bytes) => Ok(bytes.to_vec()),
        }
    }

    pub fn document(self, role: impl Into<String>) -> Result<Vec<u8>> {
        self.read(role, DOCUMENT_LIMIT)
    }
}

pub struct Set<'a> {
    pub proposal: Input<'a>,
    pub snapshot: Input<'a>,
    pub context: Input<'a>,
}

#[derive(Default)]
pub struct Selection<'a> {
    pub narrative: Option<Input<'a>>,
    pub impact: Option<(Input<'a>, &'a str)>,
    pub coverage: Option<Input<'a>>,
    pub plan: Option<Input<'a>>,
    pub review: Option<Set<'a>>,
    pub against: Option<Set<'a>>,
    pub check: Option<(Input<'a>, Set<'a>)>,
    pub demo: bool,
}

impl<'a> Selection<'a> {
    pub fn parse(args: &'a [OsString]) -> Option<Self> {
        if args.is_empty() {
            return None;
        }
        if args[0] == "--demo" {
            return match &args[1..] {
                [] => Some(Self::demo(false)),
                [name] if name == "complete" => Some(Self::demo(true)),
                _ => None,
            };
        }
        let mut selection = Self::default();
        let mut args = args.iter().map(OsString::as_os_str);
        while let Some(flag) = args.next() {
            match flag.to_str()? {
                "--narrative" if selection.narrative.is_none() => {
                    selection.narrative = Some(file(args.next()?)?)
                }
                "--impact" if selection.impact.is_none() => {
                    let ledger = file(args.next()?)?;
                    let id = args.next()?.to_str()?;
                    if id.starts_with("--") {
                        return None;
                    }
                    selection.impact = Some((ledger, id));
                }
                "--coverage" if selection.coverage.is_none() => {
                    selection.coverage = Some(file(args.next()?)?)
                }
                "--plan" if selection.plan.is_none() => selection.plan = Some(file(args.next()?)?),
                "--review" if selection.review.is_none() => {
                    selection.review = Some(set(&mut args)?)
                }
                "--against" if selection.against.is_none() => {
                    selection.against = Some(set(&mut args)?)
                }
                "--check" if selection.check.is_none() => {
                    selection.check = Some((file(args.next()?)?, set(&mut args)?))
                }
                _ => return None,
            }
        }
        if (selection.against.is_some() && selection.review.is_none())
            || (selection.review.is_some() && selection.check.is_some())
        {
            return None;
        }
        Some(selection)
    }

    fn demo(complete: bool) -> Self {
        macro_rules! sample {
            ($path:literal) => {
                Input::Sample(include_bytes!(concat!(
                    "../../../../../tests/fixtures/",
                    $path
                )))
            };
        }
        let proposal = sample!("consumer-sdk-v1/proposal-response.json");
        let snapshot = sample!("openfilm/finite-v1/video-trim.json");
        Self {
            narrative: Some(sample!("narrative-v1/n03-author-reviewed-v1.json")),
            impact: (!complete).then_some((
                sample!("narrative-v1/n04-revision-history-v1.json"),
                "b-only-detail-change",
            )),
            coverage: Some(if complete {
                sample!("narrative-video-coverage-v1/valid-complete.json")
            } else {
                sample!("narrative-video-coverage-v1/valid-unresolved.json")
            }),
            plan: Some(sample!("planner-v1/valid.json")),
            review: Some(Set {
                proposal,
                snapshot,
                context: sample!("story-review-v1/context.json"),
            }),
            against: (!complete).then_some(Set {
                proposal,
                snapshot,
                context: Input::Sample(include_bytes!("../../../scenarios/next-target.json")),
            }),
            check: None,
            demo: true,
        }
    }
}

fn file(value: &OsStr) -> Option<Input<'_>> {
    if value.is_empty() || value.as_encoded_bytes().starts_with(b"-") {
        return None;
    }
    Some(Input::File(Path::new(value)))
}

fn set<'a>(args: &mut impl Iterator<Item = &'a OsStr>) -> Option<Set<'a>> {
    Some(Set {
        proposal: file(args.next()?)?,
        snapshot: file(args.next()?)?,
        context: file(args.next()?)?,
    })
}

#[cfg(all(test, unix))]
#[test]
fn path_arguments_preserve_os_bytes_before_any_file_access() {
    use std::os::unix::ffi::OsStringExt;

    let name = OsString::from_vec(b"PRIVATE-TEST-\xff.json".to_vec());
    let args = [OsString::from("--coverage"), name];
    let Some(Input::File(path)) = Selection::parse(&args).unwrap().coverage else {
        panic!("expected a file selection");
    };
    assert_eq!(path.as_os_str(), args[1]);
}
