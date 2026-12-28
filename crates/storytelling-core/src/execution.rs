// SPDX-License-Identifier: MIT
//! Bounded, untrusted execution descriptors. Parsing never grants permission.
use crate::ValidationError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ExecutionIntentV1 {
    pub operation_id: String,
    pub idempotency_key: String,
    pub project_resource_id: String,
    pub target_revision_sha256: String,
    pub review_binding_sha256: String,
    pub proposal_sha256: String,
    pub snapshot_sha256: String,
    pub artifact_sha256: String,
    pub report_sha256: String,
    pub compiler_version: String,
    pub export_profile: String,
    pub host_profile_id: String,
    pub host_profile_sha256: String,
    pub host_version: String,
    pub host_binary_sha256: String,
    pub adapter_build_sha256: String,
    pub expected_projection_sha256: String,
    pub action: String,
}

/// A portable request identifies a decision to look up. It is never a permit.
///
/// ```compile_fail
/// use storytelling_core::execution::ExecutionRequestV1;
/// let _: ExecutionRequestV1 = serde_json::from_str("{}").unwrap();
/// ```
///
/// ```compile_fail
/// use storytelling_core::execution::ExecutionRequestV1;
/// fn relabel(x:&mut ExecutionRequestV1) { x.intent().operation_id.clear(); }
/// ```
#[derive(Debug, Clone, Serialize)]
pub struct ExecutionRequestV1 {
    schema_version: u8,
    intent: ExecutionIntentV1,
    intent_sha256: String,
    approval_ref: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutcomeV1 {
    Ready,
    Dispatching,
    Applied,
    NotApplied,
    Unknown,
    Partial,
    Rejected,
}

#[derive(Debug, Serialize)]
pub struct ExecutionReceiptV1 {
    payload: ReceiptPayloadV1,
    sha256: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReceiptPayloadV1 {
    pub schema_version: u8,
    pub operation_id: String,
    pub intent_sha256: String,
    pub project_resource_id: String,
    pub target_revision_before_sha256: String,
    pub target_revision_after_sha256: Option<String>,
    pub attempt_id: u32,
    pub operation_fence_epoch: i64,
    pub project_fence_epoch: i64,
    pub host_profile_id: String,
    pub host_profile_sha256: String,
    pub host_version: String,
    pub host_binary_sha256: String,
    pub authority_receipt_sha256: String,
    pub readback_sha256: Option<String>,
    pub quiescence_sha256: Option<String>,
    pub outcome: OutcomeV1,
    pub recorded_at_ms: i64,
}

/// A structurally checked report. Even a matching receipt hash is untrusted.
#[derive(Debug, Serialize)]
pub struct ExecutionResultV1 {
    schema_version: u8,
    operation_id: Option<String>,
    intent_sha256: Option<String>,
    outcome: OutcomeV1,
    receipt: Option<ExecutionReceiptV1>,
    error: Option<ValidationError>,
}
use serde::de::{self, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::fmt;

pub const MAX_EXECUTION_BYTES: usize = 65_536;
pub const ACTION: &str = "import_otio_isolated_project";
type Check<T> = Result<T, ValidationError>;
type Object = Map<String, Value>;

fn invalid(path: &str) -> ValidationError {
    ValidationError::new("execution.invalid_shape", path)
}
fn mismatch(path: &str) -> ValidationError {
    ValidationError::new("execution.identity_mismatch", path)
}

// Validate nesting before allocating a potentially deep tree. Syntax, escaping
// and member uniqueness (including escaped aliases) belong to the JSON decoder.
fn document(input: &[u8]) -> Check<Value> {
    if input.len() > MAX_EXECUTION_BYTES {
        return Err(ValidationError::new("execution.input_too_large", "$"));
    }
    let (mut quoted, mut escaped, mut depth) = (false, false, 0usize);
    for &b in input {
        match b {
            _ if escaped => escaped = false,
            b'\\' if quoted => escaped = true,
            b'"' => quoted = !quoted,
            b'[' | b'{' if !quoted => {
                depth += 1;
                if depth > 8 {
                    return Err(ValidationError::new("execution.limit_exceeded", "$"));
                }
            }
            b']' | b'}' if !quoted => depth = depth.saturating_sub(1),
            _ => (),
        }
    }
    let Unique(value) = serde_json::from_slice(input)
        .map_err(|_| ValidationError::new("execution.invalid_json", "$"))?;
    let root = value.as_object().ok_or_else(|| invalid("$"))?;
    version(root, "/schema_version")?;
    Ok(value)
}
fn version(o: &Object, path: &str) -> Check<()> {
    match o.get("schema_version").and_then(Value::as_number) {
        Some(n) if n.as_u64() == Some(1) => Ok(()),
        Some(n) if n.is_i64() || n.is_u64() => {
            Err(ValidationError::new("execution.unsupported_version", path))
        }
        _ => Err(invalid(path)),
    }
}

struct Unique(Value);
impl<'de> Deserialize<'de> for Unique {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(UniqueVisitor)
    }
}
struct UniqueVisitor;
impl<'de> Visitor<'de> for UniqueVisitor {
    type Value = Unique;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a JSON value with unique keys")
    }
    fn visit_unit<E>(self) -> Result<Unique, E> {
        Ok(Unique(Value::Null))
    }
    fn visit_bool<E>(self, b: bool) -> Result<Unique, E> {
        Ok(Unique(b.into()))
    }
    fn visit_str<E>(self, s: &str) -> Result<Unique, E> {
        Ok(Unique(s.into()))
    }
    fn visit_i64<E>(self, n: i64) -> Result<Unique, E> {
        Ok(Unique(n.into()))
    }
    fn visit_u64<E>(self, n: u64) -> Result<Unique, E> {
        Ok(Unique(n.into()))
    }
    fn visit_f64<E>(self, n: f64) -> Result<Unique, E> {
        Ok(Unique(n.into()))
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Unique, A::Error> {
        let mut a = Vec::new();
        while let Some(Unique(v)) = seq.next_element()? {
            a.push(v)
        }
        Ok(Unique(Value::Array(a)))
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Unique, A::Error> {
        let mut o = Object::new();
        while let Some(k) = map.next_key::<String>()? {
            if o.contains_key(&k) {
                return Err(de::Error::custom("duplicate member"));
            }
            let Unique(v) = map.next_value()?;
            o.insert(k, v);
        }
        Ok(Unique(Value::Object(o)))
    }
}
/// V1 ASCII ID or version token.
pub fn is_id(s: &str) -> bool {
    (1..=128).contains(&s.len())
        && s.as_bytes()[0].is_ascii_alphanumeric()
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
}
/// V1 lowercase SHA-256 text.
pub fn is_hash(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|c| c.is_ascii_digit() || matches!(c, b'a'..=b'f'))
}
fn closed<'a>(v: &'a Value, base: &str, keys: &[&str]) -> Check<&'a Object> {
    let o = v
        .as_object()
        .ok_or_else(|| invalid(if base.is_empty() { "$" } else { base }))?;
    if let Some(k) = o.keys().find(|k| !keys.contains(&k.as_str())) {
        // Do not echo arbitrary user text or paths.
        if !is_id(k) {
            return Err(invalid(if base.is_empty() { "$" } else { base }));
        }
        return Err(invalid(&format!("{base}/{k}")));
    }
    Ok(o)
}
fn field<'a>(o: &'a Object, base: &str, k: &str) -> Check<&'a Value> {
    o.get(k).ok_or_else(|| invalid(&format!("{base}/{k}")))
}
fn string<'a>(o: &'a Object, base: &str, k: &str, valid: fn(&str) -> bool) -> Check<&'a str> {
    field(o, base, k)?
        .as_str()
        .filter(|s| valid(s))
        .ok_or_else(|| invalid(&format!("{base}/{k}")))
}
fn checked_str(o: &Object, base: &str, k: &str, nullable: bool) -> Check<()> {
    if nullable && field(o, base, k)?.is_null() {
        return Ok(());
    }
    string(
        o,
        base,
        k,
        if k.ends_with("_sha256") {
            is_hash
        } else {
            is_id
        },
    )
    .map(|_| ())
}
fn integer(o: &Object, k: &str, low: i64, high: i64) -> Check<()> {
    let base = "/receipt/payload";
    field(o, base, k)?
        .as_i64()
        .filter(|n| (low..=high).contains(n))
        .map(|_| ())
        .ok_or_else(|| invalid(&format!("{base}/{k}")))
}
fn framed(domain: &[u8], payload: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(domain);
    h.update([0]);
    h.update((payload.len() as u64).to_be_bytes());
    h.update(payload);
    format!("{:x}", h.finalize())
}

const INTENT_FIELDS: &[&str] = &[
    "operation_id",
    "idempotency_key",
    "project_resource_id",
    "target_revision_sha256",
    "review_binding_sha256",
    "proposal_sha256",
    "snapshot_sha256",
    "artifact_sha256",
    "report_sha256",
    "compiler_version",
    "export_profile",
    "host_profile_id",
    "host_profile_sha256",
    "host_version",
    "host_binary_sha256",
    "adapter_build_sha256",
    "expected_projection_sha256",
    "action",
];
fn check_intent(v: &Value) -> Check<()> {
    let o = closed(v, "/intent", INTENT_FIELDS)?;
    for &k in INTENT_FIELDS {
        if k == "action" {
            string(o, "/intent", k, |s| s == ACTION)?;
        } else {
            checked_str(o, "/intent", k, false)?;
        }
    }
    Ok(())
}
#[derive(Serialize)]
struct Identity<'a> {
    schema_version: u8,
    intent: &'a ExecutionIntentV1,
}
fn payload(intent: &ExecutionIntentV1) -> Vec<u8> {
    // Closed string fields and an integer. Never serialize a generic JSON map.
    serde_json::to_vec(&Identity {
        schema_version: 1,
        intent,
    })
    .expect("fixed identity shape")
}
impl ExecutionRequestV1 {
    pub fn parse(bytes: &[u8]) -> Check<Self> {
        let v = document(bytes)?;
        let o = closed(
            &v,
            "",
            &["schema_version", "intent", "intent_sha256", "approval_ref"],
        )?;
        let raw = field(o, "", "intent")?;
        check_intent(raw)?;
        let digest = string(o, "", "intent_sha256", is_hash)?;
        let approval = string(o, "", "approval_ref", is_id)?;
        let intent = ExecutionIntentV1::deserialize(raw).map_err(|_| invalid("/intent"))?;
        let request = Self::build(intent, approval);
        if digest != request.intent_sha256 {
            return Err(mismatch("/intent_sha256"));
        }
        Ok(request)
    }
    /// Frame a new, untrusted descriptor. This does not establish P2 freshness.
    pub fn from_intent(intent: ExecutionIntentV1, approval_ref: &str) -> Check<Self> {
        check_intent(&serde_json::to_value(&intent).map_err(|_| invalid("/intent"))?)?;
        if !is_id(approval_ref) {
            return Err(invalid("/approval_ref"));
        }
        Ok(Self::build(intent, approval_ref))
    }
    fn build(intent: ExecutionIntentV1, approval: &str) -> Self {
        let intent_sha256 = framed(b"storytelling.execution-identity.v1", &payload(&intent));
        Self {
            schema_version: 1,
            intent,
            intent_sha256,
            approval_ref: approval.into(),
        }
    }
    pub fn identity_payload(&self) -> Vec<u8> {
        payload(&self.intent)
    }
    pub fn intent(&self) -> &ExecutionIntentV1 {
        &self.intent
    }
    pub fn intent_sha256(&self) -> &str {
        &self.intent_sha256
    }
    pub fn approval_ref(&self) -> &str {
        &self.approval_ref
    }
}
const RECEIPT_FIELDS: &[&str] = &[
    "schema_version",
    "operation_id",
    "intent_sha256",
    "project_resource_id",
    "target_revision_before_sha256",
    "target_revision_after_sha256",
    "attempt_id",
    "operation_fence_epoch",
    "project_fence_epoch",
    "host_profile_id",
    "host_profile_sha256",
    "host_version",
    "host_binary_sha256",
    "authority_receipt_sha256",
    "readback_sha256",
    "quiescence_sha256",
    "outcome",
    "recorded_at_ms",
];
const CODES: &[&str] = &[
    "input_too_large",
    "invalid_json",
    "unsupported_version",
    "invalid_shape",
    "limit_exceeded",
    "identity_mismatch",
    "stale_review",
    "idempotency_conflict",
    "writer_conflict",
    "host_mismatch",
    "target_mismatch",
    "source_mismatch",
    "unauthorized",
    "unsupported_approval",
    "approval_expired",
    "policy_changed",
    "replayed_grant",
    "storage_failure",
    "stale_owner",
    "unknown_outcome",
    "readback_mismatch",
    "partial_outcome",
    "retry_forbidden",
];
fn pointer(s: &str) -> bool {
    if s == "$" {
        return true;
    }
    if !s.starts_with('/') || s.chars().count() > 512 || s.chars().any(char::is_control) {
        return false;
    }
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '~' && !matches!(chars.next(), Some('0' | '1')) {
            return false;
        }
    }
    true
}
fn outcome(v: &Value, path: &str) -> Check<OutcomeV1> {
    // Externally tagged unit variants also accept objects in serde. V1 does not.
    if !v.is_string() {
        return Err(invalid(path));
    }
    OutcomeV1::deserialize(v).map_err(|_| invalid(path))
}
impl ExecutionReceiptV1 {
    fn parse(v: &Value) -> Check<Self> {
        use OutcomeV1::*;
        let wrapper = closed(v, "/receipt", &["payload", "sha256"])?;
        let raw = field(wrapper, "/receipt", "payload")?;
        let base = "/receipt/payload";
        let o = closed(raw, base, RECEIPT_FIELDS)?;
        version(o, "/receipt/payload/schema_version")?;
        for &k in &RECEIPT_FIELDS[1..] {
            match k {
                "attempt_id" => integer(o, k, 1, 64)?,
                "operation_fence_epoch" | "project_fence_epoch" => integer(o, k, 1, i64::MAX)?,
                "recorded_at_ms" => integer(o, k, 0, i64::MAX)?,
                "outcome" => {
                    if matches!(
                        outcome(field(o, base, k)?, "/receipt/payload/outcome")?,
                        Ready | Rejected
                    ) {
                        return Err(invalid("/receipt/payload/outcome"));
                    }
                }
                "target_revision_after_sha256" | "readback_sha256" | "quiescence_sha256" => {
                    checked_str(o, base, k, true)?
                }
                _ => checked_str(o, base, k, false)?,
            }
        }
        let payload = ReceiptPayloadV1::deserialize(raw).map_err(|_| invalid(base))?;
        if matches!(payload.outcome, Applied | NotApplied | Partial) {
            if payload.target_revision_after_sha256.is_none() {
                return Err(invalid("/receipt/payload/target_revision_after_sha256"));
            }
            if payload.readback_sha256.is_none() {
                return Err(invalid("/receipt/payload/readback_sha256"));
            }
            if payload.outcome != Partial && payload.quiescence_sha256.is_none() {
                return Err(invalid("/receipt/payload/quiescence_sha256"));
            }
        }
        let sha256 = string(wrapper, "/receipt", "sha256", is_hash)?.to_owned();
        Ok(Self { payload, sha256 })
    }
    pub fn canonical_payload(&self) -> Vec<u8> {
        serde_json::to_vec(&self.payload).expect("fixed payload shape")
    }
    pub fn payload(&self) -> &ReceiptPayloadV1 {
        &self.payload
    }
    pub fn sha256(&self) -> &str {
        &self.sha256
    }
}
impl ExecutionResultV1 {
    pub fn parse(bytes: &[u8]) -> Check<Self> {
        use OutcomeV1::*;
        let v = document(bytes)?;
        let o = closed(
            &v,
            "",
            &[
                "schema_version",
                "operation_id",
                "intent_sha256",
                "outcome",
                "receipt",
                "error",
            ],
        )?;
        checked_str(o, "", "operation_id", true)?;
        checked_str(o, "", "intent_sha256", true)?;
        let operation_id = o["operation_id"].as_str().map(String::from);
        let intent_sha256 = o["intent_sha256"].as_str().map(String::from);
        let outcome = outcome(field(o, "", "outcome")?, "/outcome")?;
        if outcome != Rejected {
            if operation_id.is_none() {
                return Err(invalid("/operation_id"));
            }
            if intent_sha256.is_none() {
                return Err(invalid("/intent_sha256"));
            }
        }
        let raw = field(o, "", "receipt")?;
        let receipt = if matches!(outcome, Ready | Rejected) {
            if !raw.is_null() {
                return Err(invalid("/receipt"));
            }
            None
        } else {
            Some(ExecutionReceiptV1::parse(raw)?)
        };
        let raw = field(o, "", "error")?;
        let error = if matches!(outcome, Ready | Dispatching | Applied) {
            if !raw.is_null() {
                return Err(invalid("/error"));
            }
            None
        } else {
            let fields = closed(raw, "/error", &["code", "path"])?;
            let code = string(fields, "/error", "code", |c| {
                c.strip_prefix("execution.")
                    .is_some_and(|s| CODES.contains(&s))
            })?;
            Some(ValidationError::new(
                code,
                string(fields, "/error", "path", pointer)?,
            ))
        };
        if let Some(r) = &receipt {
            if r.sha256 != framed(b"storytelling.execution-receipt.v1", &r.canonical_payload()) {
                return Err(mismatch("/receipt/sha256"));
            }
            if operation_id.as_ref() != Some(&r.payload.operation_id) {
                return Err(mismatch("/receipt/payload/operation_id"));
            }
            if intent_sha256.as_ref() != Some(&r.payload.intent_sha256) {
                return Err(mismatch("/receipt/payload/intent_sha256"));
            }
            if r.payload.outcome != outcome
                && !(outcome == Unknown && r.payload.outcome == Dispatching)
            {
                return Err(mismatch("/receipt/payload/outcome"));
            }
            // Check the baseline only after admitting the entire result and its receipt.
            let payload = &r.payload;
            if payload.outcome == NotApplied
                && payload.target_revision_after_sha256.as_ref()
                    != Some(&payload.target_revision_before_sha256)
            {
                return Err(mismatch("/receipt/payload/target_revision_after_sha256"));
            }
        }
        Ok(Self {
            schema_version: 1,
            operation_id,
            intent_sha256,
            outcome,
            receipt,
            error,
        })
    }
    pub fn receipt(&self) -> Option<&ExecutionReceiptV1> {
        self.receipt.as_ref()
    }
    pub fn outcome(&self) -> OutcomeV1 {
        self.outcome
    }
    pub fn error(&self) -> Option<&ValidationError> {
        self.error.as_ref()
    }
}

/// Expected identity of an already recorded attempt. Supplied separately from
/// request and receipt data. W01 has no access to a trusted store.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct AttemptContextV1<'a> {
    pub attempt_id: u32,
    pub operation_fence_epoch: i64,
    pub project_fence_epoch: i64,
    pub authority_receipt_sha256: &'a str,
}
impl ExecutionResultV1 {
    /// Compare declared identities only. This cannot prove an editor effect,
    /// authenticate a receipt, or mark an operation complete.
    pub fn check_correlation(
        &self,
        request: &ExecutionRequestV1,
        expected: &AttemptContextV1<'_>,
    ) -> Check<()> {
        let mismatch = || ValidationError::new("execution.readback_mismatch", "/readback");
        let r = self.receipt.as_ref().ok_or_else(mismatch)?.payload();
        let i = request.intent();
        if r.operation_id != i.operation_id
            || r.intent_sha256 != request.intent_sha256()
            || r.project_resource_id != i.project_resource_id
            || r.target_revision_before_sha256 != i.target_revision_sha256
            || r.host_version != i.host_version
            || r.host_profile_id != i.host_profile_id
            || r.host_profile_sha256 != i.host_profile_sha256
            || r.host_binary_sha256 != i.host_binary_sha256
            || r.authority_receipt_sha256 != expected.authority_receipt_sha256
        {
            return Err(mismatch());
        }
        if r.attempt_id != expected.attempt_id
            || r.operation_fence_epoch != expected.operation_fence_epoch
            || r.project_fence_epoch != expected.project_fence_epoch
        {
            return Err(ValidationError::new("execution.stale_owner", "/attempt"));
        }
        Ok(())
    }
}
