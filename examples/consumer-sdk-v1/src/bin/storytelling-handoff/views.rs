// SPDX-License-Identifier: MIT
use crate::report::{Failure, Language, Priority, Report, Result};
use storytelling_engine::consumer_v1 as sdk;

fn source(report: &mut Report, tag: &sdk::NarrativeSourceTagV1) {
    let detail = match report.lang {
        Language::English => "",
        Language::Chinese => match tag.origin {
            sdk::NarrativeOriginV1::SuppliedObservation => " · 提供者的描述",
            sdk::NarrativeOriginV1::AuthorInterpretation => " · 作者的解讀",
            sdk::NarrativeOriginV1::CreativeProposal => " · 創作構想",
        },
    };
    report.line(&format!(
        "  {}@{} ({}){detail}",
        tag.unit_id,
        tag.revision,
        tag.origin.as_str()
    ));
}

pub fn narrative(r: &mut Report, bytes: &[u8]) -> Result<()> {
    let document = sdk::render_narrative(bytes)?;
    r.line(&format!(
        "{}@{}",
        document.document_id, document.document_revision
    ));
    if let Language::Chinese = r.lang {
        r.line("來源標記只說明內容從哪裡來，事實還要另外查證。");
    }
    for variant in document.variants {
        match variant {
            sdk::NarrativeProjectedVariantV1::SpokenOutline { id, beats, .. } => {
                r.line(&format!(
                    "{id}  {}",
                    r.lang.text("Spoken outline", "口述大綱")
                ));
                for beat in beats {
                    source(r, &beat.source);
                }
            }
            sdk::NarrativeProjectedVariantV1::SingleIllustration { id, sources, .. } => {
                r.line(&format!("{id}  {}", r.lang.text("Illustration", "插畫")));
                for tag in sources {
                    source(r, &tag);
                }
            }
        }
    }
    r.narrative_source = Some((document.document_id, document.document_revision));
    Ok(())
}

pub fn impact(r: &mut Report, bytes: &[u8], id: &str) -> Result<()> {
    // The SDK checks the change identifier before parsing the ledger.
    let event = sdk::query_impact(bytes, id)?;
    let history = sdk::track_revisions(bytes)?;
    let lang = r.lang;
    r.line(&format!(
        "{}  {}  {}",
        history.document_id, event.id, event.kind
    ));
    let Some(unit) = event.unit_id.as_deref() else {
        return Err(Failure::Presentation);
    };
    if let (Some(from), Some(to)) = (event.from_revision, event.to_revision) {
        r.line(&format!("{unit}@{from} → {unit}@{to}"));
    }
    let count = event.affected_variants.len();
    if count == 0 {
        r.line(lang.text("No directly affected variants", "沒有直接受影響的版本"));
        return Ok(());
    }
    match lang {
        Language::English => r.line(&format!("Direct references at the time  {count}")),
        Language::Chinese => r.line(&format!("當時有 {count} 個版本引用這筆來源。")),
    }
    let mut recheck = 0;
    let mut first_recheck = None;
    for id in &event.affected_variants {
        let variant = history
            .current_variants
            .iter()
            .find(|v| &v.variant_id == id)
            .ok_or(Failure::Presentation)?;
        let draft = format!("{id}@{}", variant.revision);
        let detail = match (lang, variant.status.as_str()) {
            (Language::Chinese, "current") => " · 引用的來源都已是最新版",
            (Language::Chinese, "needs_review") => " · 有來源已更新，請再核對",
            _ => "",
        };
        r.line(&format!(
            "{}  {draft}  {}{detail}",
            lang.text("Latest", "最新狀態"),
            variant.status
        ));
        if !variant.stale_source_refs.is_empty() {
            recheck += 1;
        }
        for stale in &variant.stale_source_refs {
            let current = history
                .source_history
                .iter()
                .rev()
                .find(|s| s.unit_id == stale.unit_id)
                .ok_or(Failure::Presentation)?;
            let source = format!("{}@{}", stale.unit_id, stale.revision);
            let latest = format!("{}@{}", current.unit_id, current.revision);
            r.line(&format!(
                "  {}  {source} → {latest}",
                lang.text("Recheck source", "請再核對來源")
            ));
            // This draft may now need a different check from the selected event.
            if stale.unit_id != unit {
                match lang {
                    Language::English => r.line(&format!(
                        "  The pending check concerns a different source from {unit}."
                    )),
                    Language::Chinese => r.line(&format!(
                        "  這次查的是 {unit}，目前要核對的是另一筆來源 {}。",
                        stale.unit_id
                    )),
                }
            } else if event.from_revision != Some(stale.revision) {
                r.line(lang.text(
                    "  This source changed again later.",
                    "  這筆來源後來又改過。",
                ));
            }
            first_recheck.get_or_insert_with(|| match lang {
                Language::English => format!("Recheck {source} in {draft}."),
                Language::Chinese => {
                    format!("請對照 {latest}，確認 {draft} 引用的 {source} 是否要更新。")
                }
            });
        }
        for decision in history
            .author_decisions
            .iter()
            .filter(|d| &d.variant_id == id)
        {
            let proposal = &decision.proposal_ref;
            let note = match lang {
                Language::English => "",
                Language::Chinese => match decision.decision {
                    sdk::NarrativeAuthorDecisionV1::Accepted => " · 作者當時採用了這個構想",
                    sdk::NarrativeAuthorDecisionV1::Edited => " · 作者當時修改了這個構想",
                    sdk::NarrativeAuthorDecisionV1::Declined => " · 作者當時沒採用這個構想",
                },
            };
            r.line(&format!(
                "  {}  {id}@{}  creative_proposal {}@{}  {}{note}",
                lang.text("Author decision", "當時的決定"),
                decision.variant_revision,
                proposal.unit_id,
                proposal.revision,
                decision.decision.as_str()
            ));
        }
    }
    if let Some(step) = first_recheck {
        r.follow_up(
            Priority::Variant,
            format!(
                "{}  {recheck}/{count}",
                lang.text("Recheck variants", "要再核對來源的版本")
            ),
            step,
        );
    }
    Ok(())
}

fn time(value: &sdk::TimeValue) -> String {
    format!("{}/{}", value.numerator, value.denominator)
}

// Use the planner's common clock. Only show a decimal if it is exact to
// the millisecond. Keep the raw SDK times in the detailed report.
fn prompt_seconds(ticks: u64, rate: u64) -> String {
    let (mut divisor, mut rest) = (rate, ticks);
    while rest != 0 {
        (divisor, rest) = (rest, divisor % rest);
    }
    let (n, d) = (ticks / divisor, rate / divisor);
    if d == 1 {
        return n.to_string();
    }
    if !1000_u64.is_multiple_of(d) {
        return format!("{n}/{d}");
    }
    // Scale only the remainder, which is smaller than d.
    let millis = (n % d) * (1000 / d);
    let seconds = format!("{}.{millis:03}", n / d);
    seconds.trim_end_matches('0').to_owned()
}

fn duration_prompt(
    lang: Language,
    result: &sdk::PlannedStoryV1,
    target: &sdk::TimeValue,
) -> Option<(String, String)> {
    let rate = result.content_clock_rate.parse::<u64>().ok()?;
    if rate == 0 {
        return None;
    }
    let ticks = |v: &sdk::TimeValue| {
        let n = v.numerator.parse::<u64>().ok()?;
        let d = v.denominator.parse::<u64>().ok()?;
        if d == 0 || !rate.is_multiple_of(d) {
            return None;
        }
        n.checked_mul(rate / d)
    };
    let actual = ticks(&result.total_duration)?;
    let goal = ticks(target)?;
    let gap = prompt_seconds(actual.abs_diff(goal), rate);
    let over = actual > goal;
    let actual = prompt_seconds(actual, rate);
    let goal = prompt_seconds(goal, rate);
    Some(match (lang, over) {
        (Language::English, true) => (
            format!("{gap} s over"),
            format!("The {actual} s cut is {gap} s over the {goal} s target."),
        ),
        (Language::English, false) => (
            format!("{gap} s short"),
            format!("The {actual} s cut is {gap} s short of the {goal} s target."),
        ),
        (Language::Chinese, true) => (
            format!("多了 {gap} 秒"),
            format!("這版長 {actual} 秒，比 {goal} 秒的目標多了 {gap} 秒。"),
        ),
        (Language::Chinese, false) => (
            format!("還差 {gap} 秒"),
            format!("這版長 {actual} 秒，離 {goal} 秒的目標還差 {gap} 秒。"),
        ),
    })
}

fn window(range: &sdk::SourceRange) -> String {
    format!("[{}, {}) s", time(&range.start), time(&range.end))
}

pub fn coverage(r: &mut Report, bytes: &[u8]) -> Result<()> {
    let result = sdk::video_coverage(bytes)?;
    let story = &result.narrative_ref;
    let catalog = &result.asset_catalog_ref;
    let lang = r.lang;
    r.line(&format!(
        "{}  {}@{}  {}  {}@{}",
        result.coverage_id,
        story.document_id,
        story.document_revision,
        story.variant_id,
        catalog.catalog_id,
        catalog.revision
    ));
    if result.ready_for_planning {
        r.line(lang.text(
            "Planning ready · declared mappings only",
            "可以開始排鏡頭 · 目前只核對了素材對照表",
        ));
    } else {
        r.line(lang.text(
            "Planning blocked · check the missing shots below",
            "還不能排鏡頭 · 請查看下方缺畫面的段落",
        ));
        r.line(lang.text(
            "Check the shot selection before scheduling a pickup.",
            "先確認有沒有選好代表鏡頭，再決定要不要補拍。",
        ));
    }
    let mut missing = 0;
    let mut first_missing = None;
    let mut first_use = std::collections::BTreeMap::new();
    for mapping in &result.mappings {
        let unit = &mapping.unit_ref;
        let id = format!("{}@{}", unit.unit_id, unit.revision);
        if let (Some(asset), Some(range)) = (&mapping.asset_ref, &mapping.source_range) {
            r.line(&format!(
                "  {id}  {}@{}  {}",
                asset.asset_id,
                asset.revision,
                window(range)
            ));
            // Compare validated, reduced fractions before any display formatting.
            let key = (
                asset.asset_id.as_str(),
                asset.revision,
                range.start.numerator.as_str(),
                range.start.denominator.as_str(),
                range.end.numerator.as_str(),
                range.end.denominator.as_str(),
            );
            if let Some(first) = first_use.get(&key) {
                let note = match lang {
                    Language::English => format!(
                        "    {id} uses the same source range as {first}. Keep it if the replay is intentional."
                    ),
                    Language::Chinese => {
                        format!("    {id} 和 {first} 選到同一段素材。如果是刻意重播，可以保留。")
                    }
                };
                r.line(&note);
            } else {
                first_use.insert(key, id);
            }
        } else {
            missing += 1;
            first_missing.get_or_insert_with(|| id.clone());
            r.line(&format!(
                "  {id}  {}",
                lang.text("Missing footage", "缺少素材")
            ));
            if !r.share
                && let Some(reason) = &mapping.reason
            {
                if reason.contains(['/', '\\']) {
                    r.line(lang.text(
                        "    Reason hidden · possible path or link. Check the source locally.",
                        "    備註可能含有檔案路徑或網址，已隱藏。請在自己的電腦上看原檔。",
                    ));
                } else {
                    // Quoted text keeps controls and bidirectional overrides out of the terminal.
                    r.line(&format!("    {}  {reason:?}", lang.text("Reason", "備註")));
                }
            }
        }
    }
    if let Some(id) = first_missing {
        let step = match lang {
            Language::English => format!("Check the missing shot for {id}."),
            Language::Chinese => format!("請先看看 {id} 這一段缺哪個鏡頭。"),
        };
        r.follow_up(
            Priority::Coverage,
            format!(
                "{}  {missing}/{}",
                lang.text("Missing units", "還缺畫面的段落"),
                result.mappings.len()
            ),
            step,
        );
    }
    for diagnostic in result.diagnostics {
        r.line(&format!("  {}  {}", diagnostic.code, diagnostic.path));
    }
    r.coverage_source = Some((story.document_id.clone(), story.document_revision));
    Ok(())
}

pub fn plan(r: &mut Report, bytes: &[u8]) -> Result<()> {
    let result = sdk::plan_story(bytes)?;
    r.line(&format!(
        "{}  {}",
        r.lang.text("Proposed order", "建議的鏡頭順序"),
        result.plan.plan_id
    ));
    for (i, shot) in result.plan.shots.iter().enumerate() {
        r.line(&format!(
            "  {}. {}  {}",
            i + 1,
            shot.asset_id,
            window(&shot.source_range)
        ));
    }
    r.line(&format!(
        "{}  {} s",
        r.lang.text("Total", "總長"),
        time(&result.total_duration)
    ));
    let lang = r.lang;
    if let Some(target) = &result.brief_audit.preferences.target_duration {
        use sdk::TargetStatusV1::*;
        let label = match result.target_status {
            Above => lang.text("Above target", "超過目標"),
            Below => lang.text("Below target", "未達目標"),
            Met => lang.text("Target met", "符合目標"),
            NotRequested => lang.text("No target requested", "未設定目標"),
        };
        let status = format!("{label}  {} s", time(target));
        if matches!(result.target_status, Above | Below) {
            let label = lang.text("Check duration", "請確認片長");
            let mut summary = format!("{label}  {status}");
            let step = if let Some((gap, prompt)) = duration_prompt(lang, &result, target) {
                summary.push_str(&format!(" · {gap}"));
                prompt
            } else {
                // If a future clock cannot be represented, retain the exact SDK fields.
                let actual = time(&result.total_duration);
                format!("{label}  {actual} s / {} s", time(target))
            };
            r.follow_up(Priority::Duration, summary, step);
        }
        r.line(&status);
    }
    for skipped in result.skipped_candidates {
        use sdk::SkippedReasonV1::*;
        let reason = match skipped.reason {
            Excluded => lang.text("excluded", "已排除"),
            NotNeeded => lang.text("not-needed", "已達目標"),
            ShotLimit => lang.text("shot-limit", "超過鏡頭數上限"),
            DurationLimit => lang.text("duration-limit", "超過片長上限"),
        };
        r.line(&format!(
            "{}  {}  {reason}",
            lang.text("Skipped", "未選用"),
            skipped.asset_id
        ));
    }
    for warning in result.brief_audit.warnings {
        let reason = match warning.kind {
            sdk::BriefWarningKindV1::UnknownPreferredAsset => {
                lang.text("unknown-preferred-asset", "偏好的素材不在清單內")
            }
            sdk::BriefWarningKindV1::ExcludedPreference => {
                lang.text("excluded-preference", "偏好的素材已排除")
            }
        };
        r.line(&format!(
            "{reason}  {}  {}",
            warning.asset_ids.join(", "),
            warning.path
        ));
    }
    Ok(())
}
