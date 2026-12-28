// SPDX-License-Identifier: MIT
use crate::report::{Failure, Language, Priority, Report, Result};
use crate::selection::{Input, Set};
use serde_json::{Value, value::RawValue};
use std::collections::BTreeMap;
use storytelling_engine::consumer_v1 as sdk;

// Selected response bytes include any trailing whitespace. Only the SDK
// interprets them, even when comparing two seemingly identical selections.
struct Selected {
    proposal: Vec<u8>,
    snapshot: Vec<u8>,
    context: Vec<u8>,
}

impl Selected {
    fn read(set: Set<'_>, flag: &'static str) -> Result<Self> {
        let role = |name| format!("{flag} {name}");
        Ok(Self {
            proposal: set.proposal.read(role("proposal"), 4_194_336)?,
            snapshot: set.snapshot.document(role("snapshot"))?,
            context: set.context.read(role("context"), 65_536)?,
        })
    }

    fn compare(&self, bundle: &[u8]) -> Result<sdk::ReviewFreshnessReportV1> {
        Ok(sdk::check_story_review(
            bundle,
            &self.proposal,
            &self.snapshot,
            &self.context,
        )?)
    }

    // Read the display fields only after the SDK validates this exact context.
    fn describe(&self, r: &mut Report, role: &str) -> Result<String> {
        let context =
            serde_json::from_slice::<Value>(&self.context).map_err(|_| Failure::Presentation)?;
        let field = |key: &str| {
            context
                .pointer(key)
                .and_then(Value::as_str)
                .ok_or(Failure::Presentation)
        };
        let target = field("/target_revision")?;
        r.line(&format!("{role}  {target}"));
        r.line(&format!(
            "  {}  {}  {}  {}  {}",
            r.lang
                .text("Declared project and host", "檔案列出的專案與剪輯軟體"),
            field("/project_id")?,
            field("/host/id")?,
            field("/host/version")?,
            field("/host/profile_id")?
        ));
        let choices = context["loss_choices"]
            .as_array()
            .ok_or(Failure::Presentation)?;
        let losses = choices.iter().filter_map(Value::as_str).collect::<Vec<_>>();
        r.line(&format!(
            "  {}  {}",
            r.lang
                .text("Declared loss choices", "檔案列為可接受的轉換限制"),
            if losses.is_empty() {
                r.lang.text("none", "無")
            } else {
                &losses.join(", ")
            }
        ));
        Ok(target.to_owned())
    }
}

fn identity(r: &mut Report, record: &sdk::ReviewRecordV1) {
    r.line(&format!("  binding_sha256   {}", record.binding_sha256));
    r.line(&format!(
        "  plan_sha256      {}",
        record.identity.plan_sha256
    ));
    r.line(&format!(
        "  artifact_sha256  {}",
        record.identity.artifact_sha256
    ));
}

fn member<'a>(bytes: &'a [u8], key: &str) -> Result<&'a str> {
    let fields: BTreeMap<String, &RawValue> =
        serde_json::from_slice(bytes).map_err(|_| Failure::Presentation)?;
    fields
        .get(key)
        .map(|value| value.get())
        .ok_or(Failure::Presentation)
}

// Only inspect the compiler's immutable output. Never treat a supplied
// bundle's arbitrary OTIO metadata as trusted display text.
fn prepared_plan(r: &mut Report, bytes: &[u8]) -> Result<()> {
    let id: String =
        serde_json::from_str(member(bytes, "name")?).map_err(|_| Failure::Presentation)?;
    let metadata = member(bytes, "metadata")?;
    let story = member(metadata.as_bytes(), "storytelling")?;
    let digest: String = serde_json::from_str(member(story.as_bytes(), "proposal_sha256")?)
        .map_err(|_| Failure::Presentation)?;
    r.line(&format!(
        "{}  {id}",
        r.lang.text("Prepared plan", "原始提案")
    ));
    r.line(&format!("  proposal_sha256  {digest}"));
    Ok(())
}

fn freshness(r: &mut Report, result: sdk::ReviewFreshnessReportV1, target: &str) {
    let lang = r.lang;
    if result.current {
        r.line(lang.text(
            "Review current · supplied declarations match, no approval",
            "審查仍適用 · 資料和上次審查相符，仍須取得剪輯授權",
        ));
    } else {
        let changed = |name: &str| result.stale_fields.iter().any(|field| field == name);
        let step = if changed("context.project_id") {
            lang.text(
                "Confirm which project the review belongs to.",
                "請先確認這份審查是給哪個專案用的。",
            )
            .into()
        } else if changed("context.target_revision") {
            match lang {
                Language::English => {
                    format!("Check whether {target} is the intended target revision.")
                }
                Language::Chinese => format!("請先確認這次要審的是不是 {target}。"),
            }
        } else if changed("context.loss_choices") {
            lang.text(
                "Recheck the declared loss choices.",
                "請再確認這次能接受哪些轉換限制。",
            )
            .into()
        } else if changed("context.host.binary_sha256") {
            lang.text(
                "Compare the editor build identifiers. The version label alone is insufficient.",
                "核對剪輯軟體的建置識別碼，別只看版本號。",
            )
            .into()
        } else if result
            .stale_fields
            .iter()
            .any(|field| field.starts_with("context.host."))
        {
            lang.text(
                "Check the intended editor, version, profile and declared capabilities.",
                "核對預計使用的剪輯軟體、版本、設定檔和聲明支援的功能。",
            )
            .into()
        } else if result.stale_fields.len() == 1 && changed("artifact") {
            lang.text(
                "Compare the original proposal bytes, including any final newline.",
                "請逐位元組比對原始提案，連檔尾的換行也要看。",
            )
            .into()
        } else {
            lang.text(
                "Recheck the changed review inputs.",
                "請再核對這次改過的審查資料。",
            )
            .into()
        };
        r.follow_up(
            Priority::Review,
            format!(
                "{}  {}",
                lang.text("Recheck review", "審查時要再確認的項目"),
                result.stale_fields.join(", ")
            ),
            step,
        );
        r.line(lang.text(
            "Review stale · review the changed inputs before handoff",
            "審查已過期 · 資料有變，請先重新審查再交接",
        ));
        r.line(&format!(
            "{}  {}",
            lang.text("Stale fields", "變更欄位"),
            result.stale_fields.join(", ")
        ));
        if changed("artifact") {
            r.line(lang.text(
                "Compare the exact proposal bytes, snapshot and review choices. Even a final newline can matter.",
                "請比對原始提案、快照和審查選項。提案末尾多一個換行也可能改變匯出結果。",
            ));
        }
    }
}

pub fn prepare(r: &mut Report, original: Set<'_>, against: Option<Set<'_>>) -> Result<()> {
    let selected = Selected::read(original, "--review")?;
    let prepared =
        sdk::prepare_story_review(&selected.proposal, &selected.snapshot, &selected.context)?;
    let comparison = against
        .map(|set| Selected::read(set, "--against"))
        .transpose()?;
    let current = comparison.as_ref().unwrap_or(&selected);
    let result = current.compare(prepared.bundle_json())?;
    let lang = r.lang;
    let original_target = selected.describe(r, lang.text("Prepared target", "原定審查版本"))?;
    let target = if comparison.is_some() {
        current.describe(r, lang.text("Checked target", "這次要核對的版本"))?
    } else {
        original_target
    };
    freshness(r, result, &target);
    r.line(&format!(
        "{}  {} bytes",
        lang.text("Prepared OTIO", "原始 OTIO"),
        prepared.compiled_otio().len()
    ));
    prepared_plan(r, prepared.compiled_otio())?;
    identity(r, prepared.record());
    Ok(())
}

pub fn check(r: &mut Report, bundle: Input<'_>, current: Set<'_>) -> Result<()> {
    let bytes = bundle.read("--check bundle", 4_292_672)?;
    let selected = Selected::read(current, "--check")?;
    let result = selected.compare(&bytes)?;
    // Display the validated portable record without parsing the embedded OTIO.
    // The original target was hashed in this bundle, so only label today's input.
    let review =
        serde_json::from_str(member(&bytes, "review")?).map_err(|_| Failure::Presentation)?;
    let target = selected.describe(r, r.lang.text("Checked target", "這次要核對的版本"))?;
    freshness(r, result, &target);
    r.line(
        r.lang
            .text("Supplied bundle identities", "原審查包的識別碼"),
    );
    identity(r, &review);
    Ok(())
}
