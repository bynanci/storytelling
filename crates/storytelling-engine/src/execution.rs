// SPDX-License-Identifier: MIT
//! Pure P2 binding and consistency checks. No host calls, journal writes or permits.
use storytelling_core::ValidationError;
use storytelling_core::execution::ExecutionRequestV1;

#[derive(Clone, Copy)]
pub struct ProjectionV1<'a> {
    pub artifact_sha256: &'a str,
    pub bytes: &'a [u8],
}

/// Owns the exact recompiled review. Neither a permit nor native host evidence.
///
/// ```compile_fail
/// use storytelling_engine::execution::BoundExecutionIntentV1;
/// let forged = BoundExecutionIntentV1 {request: todo!(), review: todo!()};
/// ```
///
/// ```compile_fail
/// use storytelling_engine::execution::BoundExecutionIntentV1;
/// let _:BoundExecutionIntentV1 = serde_json::from_str("{}").unwrap();
/// ```
///
/// ```compile_fail
/// use storytelling_engine::execution::BoundExecutionIntentV1;
/// fn mutate(x: &mut BoundExecutionIntentV1) { x.compiled_otio()[0]=0; }
/// ```
///
/// ```compile_fail
/// use storytelling_engine::execution::BoundExecutionIntentV1;
/// let _:BoundExecutionIntentV1 = Default::default();
/// ```
pub struct BoundExecutionIntentV1 {
    request: ExecutionRequestV1,
    review: crate::BoundStoryReviewV1,
    host: storytelling_core::review::ReviewHostContextV1,
    sources: Vec<(String, String)>,
}
impl BoundExecutionIntentV1 {
    pub fn request(&self) -> &ExecutionRequestV1 {
        &self.request
    }
    pub fn compiled_otio(&self) -> &[u8] {
        self.review.compiled_otio()
    }
}
use crate::review_binding::sha256_hex;

/// Compare a portable request with an actual P2 compilation of current inputs.
/// The supplied projection is a profile declaration correlated to the artifact.
/// Its semantics still require a registered profile and independent native readback.
pub fn bind_execution_intent(
    bytes: &[u8],
    proposal: &[u8],
    snapshot: &[u8],
    context: &[u8],
    projection: ProjectionV1<'_>,
) -> Result<BoundExecutionIntentV1, ValidationError> {
    if bytes.len() > storytelling_core::execution::MAX_EXECUTION_BYTES
        || proposal.len() > crate::MAX_STORY_PROPOSAL_BYTES
        || snapshot.len() > crate::MAX_INPUT_BYTES
        || context.len() > crate::MAX_REVIEW_CONTEXT_BYTES
        || projection.bytes.len() > 16_777_216
    {
        return Err(ValidationError::new("execution.input_too_large", "$"));
    }
    let request = ExecutionRequestV1::parse(bytes)?;
    let i = request.intent();
    let stale = || ValidationError::new("execution.stale_review", "/intent/review_binding_sha256");
    let ctx = crate::parse_review_context(context).map_err(|_| stale())?;
    if i.project_resource_id != ctx.project_id
        || i.target_revision_sha256 != ctx.target_revision
        || i.host_profile_id != ctx.host.profile_id
        || i.host_version != ctx.host.version
        || i.host_binary_sha256 != ctx.host.binary_sha256
        || i.proposal_sha256 != sha256_hex(proposal)
        || i.snapshot_sha256 != sha256_hex(snapshot)
    {
        return Err(stale());
    }
    let review = crate::prepare_story_review(proposal, snapshot, context).map_err(|_| stale())?;
    let record = review.record();
    let id = &record.identity;
    if i.review_binding_sha256 != record.binding_sha256
        || i.artifact_sha256 != id.artifact_sha256
        || i.report_sha256 != id.report_sha256
        || i.compiler_version != id.compiler_version
        || i.export_profile != id.profile_id
        || i.artifact_sha256 != sha256_hex(review.compiled_otio())
    {
        return Err(stale());
    }
    if projection.bytes.is_empty()
        || projection.artifact_sha256 != id.artifact_sha256
        || sha256_hex(projection.bytes) != i.expected_projection_sha256
    {
        return Err(ValidationError::new(
            "execution.identity_mismatch",
            "/intent_sha256",
        ));
    }
    // Read the selected assets only after P2 validated the exact proposal.
    #[derive(serde::Deserialize)]
    struct Selected {
        planning: storytelling_core::planner::PlannedStoryV1,
    }
    let selected: Selected = serde_json::from_slice(proposal).map_err(|_| stale())?;
    let sources = selected
        .planning
        .plan
        .assets
        .into_iter()
        .map(|a| (a.id, a.content_hash))
        .collect();
    Ok(BoundExecutionIntentV1 {
        request,
        review,
        host: ctx.host,
        sources,
    })
}

/// Synthetic, out-of-band facts for a pure consistency check. No serde input,
/// network, host callback, trusted-clock access, grant consumption or permits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalDecisionV1<'a> {
    pub approval_ref: &'a str,
    pub intent_sha256: &'a str,
    pub operation_id: &'a str,
    pub resource: &'a str,
    pub action: &'a str,
    pub principal: &'a str,
    pub session: &'a str,
    pub executor: &'a str,
    pub confirmation_sha256: &'a str,
    pub issued_ms: i64,
    pub expires_ms: i64,
    pub policy_epoch: u64,
    pub revoked: bool,
    pub consumed: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApprovalObservationV1<'a> {
    Absent,
    Unsupported,
    Local(&'a LocalDecisionV1<'a>),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SessionV1<'a> {
    pub principal: &'a str,
    pub session: &'a str,
    pub executor: &'a str,
    pub policy_epoch: u64,
    /// None if the local clock is unavailable, uncertain or rolled back.
    pub now_ms: Option<i64>,
    pub permitted: bool,
    pub approval: ApprovalObservationV1<'a>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PriorAttemptV1<'a> {
    None,
    /// The operation ID or key already maps to a descriptor. The engine
    /// cannot establish read permission, return a cached receipt or retry.
    Recorded {
        intent_sha256: &'a str,
        outcome: storytelling_core::execution::OutcomeV1,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TargetObservationV1<'a> {
    pub canonical_resource: &'a str,
    pub baseline_sha256: &'a str,
    pub isolated_empty: bool,
    pub exclusive: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HostObservationV1<'a> {
    pub id: &'a str,
    pub profile_id: &'a str,
    pub profile_sha256: &'a str,
    pub version: &'a str,
    pub binary_sha256: &'a str,
    pub adapter_sha256: &'a str,
    pub capabilities: &'a [String],
    pub profile_available: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PreflightFactsV1<'a> {
    pub prior: PriorAttemptV1<'a>,
    pub writer_conflict: bool,
    pub quarantined: bool,
    pub host: HostObservationV1<'a>,
    pub target: Option<TargetObservationV1<'a>>,
    /// Actual source IDs and digest observations declared by the test harness.
    pub sources: &'a [(&'a str, &'a str)],
    pub sources_immutable: bool,
    pub session: Option<SessionV1<'a>>,
}
impl BoundExecutionIntentV1 {
    /// Check declared observations for consistency only. Success returns unit,
    /// never an execution permit, a lock, a receipt, or proof of host truth.
    pub fn check_preflight(&self, f: &PreflightFactsV1<'_>) -> Result<(), ValidationError> {
        use storytelling_core::execution::OutcomeV1;
        let i = self.request.intent();
        if let PriorAttemptV1::Recorded {
            intent_sha256,
            outcome,
        } = f.prior
        {
            let code = if intent_sha256 != self.request.intent_sha256() {
                "execution.idempotency_conflict"
            } else if matches!(outcome, OutcomeV1::Unknown | OutcomeV1::Dispatching) {
                "execution.unknown_outcome"
            } else {
                "execution.retry_forbidden"
            };
            return Err(ValidationError::new(code, "/intent/operation_id"));
        }
        if f.quarantined || f.writer_conflict {
            return Err(ValidationError::new(
                "execution.writer_conflict",
                "/intent/project_resource_id",
            ));
        }
        let host = &f.host;
        if !host.profile_available
            || host.id != self.host.id
            || host.profile_id != i.host_profile_id
            || host.profile_sha256 != i.host_profile_sha256
            || host.version != i.host_version
            || host.binary_sha256 != i.host_binary_sha256
            || host.adapter_sha256 != i.adapter_build_sha256
            || host.capabilities != self.host.declared_capabilities
        {
            return Err(ValidationError::new(
                "execution.host_mismatch",
                "/intent/host_profile_id",
            ));
        }
        let t = f.target.ok_or_else(|| {
            ValidationError::new("execution.target_mismatch", "/intent/project_resource_id")
        })?;
        if !t.exclusive
            || !t.isolated_empty
            || t.canonical_resource != i.project_resource_id
            || t.baseline_sha256 != i.target_revision_sha256
        {
            return Err(ValidationError::new(
                "execution.target_mismatch",
                "/intent/target_revision_sha256",
            ));
        }
        if !f.sources_immutable
            || f.sources.len() != self.sources.len()
            || !self
                .sources
                .iter()
                .all(|(id, hash)| f.sources.contains(&(id.as_str(), hash.as_str())))
        {
            return Err(ValidationError::new(
                "execution.source_mismatch",
                "/sources",
            ));
        }
        self.check_decision(f.session)
    }

    fn check_decision(&self, session: Option<SessionV1<'_>>) -> Result<(), ValidationError> {
        let deny = |code: &str| ValidationError::new(code, "/approval_ref");
        let unauthorized = || deny("execution.unauthorized");
        let session = session.filter(|s| s.permitted).ok_or_else(unauthorized)?;
        let g = match session.approval {
            ApprovalObservationV1::Absent => return Err(unauthorized()),
            ApprovalObservationV1::Unsupported => {
                return Err(deny("execution.unsupported_approval"));
            }
            ApprovalObservationV1::Local(g) => g,
        };
        let i = self.request.intent();
        if g.approval_ref != self.request.approval_ref()
            || g.operation_id != i.operation_id
            || g.resource != i.project_resource_id
            || g.action != i.action
            || g.intent_sha256 != self.request.intent_sha256()
            || g.principal != session.principal
            || g.session != session.session
            || g.executor != session.executor
            || [g.principal, g.session, g.executor]
                .into_iter()
                .any(|s| !storytelling_core::execution::is_id(s))
            || !storytelling_core::execution::is_hash(g.confirmation_sha256)
        {
            return Err(unauthorized());
        }
        if g.issued_ms < 0
            || g.expires_ms <= g.issued_ms
            || g.expires_ms - g.issued_ms > 300_000
            || !session
                .now_ms
                .is_some_and(|now| (g.issued_ms..g.expires_ms).contains(&now))
        {
            return Err(deny("execution.approval_expired"));
        }
        if g.revoked || g.policy_epoch != session.policy_epoch {
            return Err(deny("execution.policy_changed"));
        }
        if g.consumed {
            return Err(deny("execution.replayed_grant"));
        }
        Ok(())
    }
}
