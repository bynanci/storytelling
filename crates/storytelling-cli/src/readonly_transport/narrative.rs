// SPDX-License-Identifier: MIT
//! Binding-owned projection. Preserve the source origin and backend order.
use sdk::NarrativeProjectedVariantV1 as Variant;
use serde::Serialize;
use storytelling_engine::consumer_v1 as sdk;
#[derive(Serialize)]
pub(super) struct Narrative<'a> {
    schema_version: u32,
    document_id: &'a str,
    document_revision: u32,
    purpose: &'a str,
    audience: &'a str,
    variants: Vec<View<'a>>,
}
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum View<'a> {
    SpokenOutline {
        id: &'a str,
        name: &'a str,
        beats: Vec<Beat<'a>>,
    },
    SingleIllustration {
        id: &'a str,
        name: &'a str,
        sources: Vec<Tag<'a>>,
        brief: &'a str,
    },
}
#[derive(Serialize)]
struct Beat<'a> {
    id: &'a str,
    source: Tag<'a>,
    text: &'a str,
}
#[derive(Serialize)]
struct Tag<'a> {
    unit_id: &'a str,
    revision: u32,
    origin: sdk::NarrativeOriginV1,
}
fn tag(source: &sdk::NarrativeSourceTagV1) -> Tag<'_> {
    Tag {
        unit_id: &source.unit_id,
        revision: source.revision,
        origin: source.origin,
    }
}
impl<'a> From<&'a sdk::NarrativeProjectionV1> for Narrative<'a> {
    fn from(n: &'a sdk::NarrativeProjectionV1) -> Self {
        Self {
            schema_version: n.schema_version,
            document_id: &n.document_id,
            document_revision: n.document_revision,
            purpose: &n.purpose,
            audience: &n.audience,
            variants: n
                .variants
                .iter()
                .map(|v| match v {
                    Variant::SpokenOutline { id, name, beats } => View::SpokenOutline {
                        id,
                        name,
                        beats: beats
                            .iter()
                            .map(|b| Beat {
                                id: &b.id,
                                source: tag(&b.source),
                                text: &b.text,
                            })
                            .collect(),
                    },
                    Variant::SingleIllustration {
                        id,
                        name,
                        sources,
                        brief,
                    } => View::SingleIllustration {
                        id,
                        name,
                        sources: sources.iter().map(tag).collect(),
                        brief,
                    },
                })
                .collect(),
        }
    }
}
