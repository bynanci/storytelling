// SPDX-License-Identifier: MIT
use serde_json::Value;
use storytelling_engine::consumer_v1::SdkErrorV1;

#[derive(Clone, Copy)]
pub enum Language {
    English,
    Chinese,
}

impl Language {
    pub fn text(self, en: &'static str, zh: &'static str) -> &'static str {
        match self {
            Self::English => en,
            Self::Chinese => zh,
        }
    }
}

pub enum Failure {
    Read(String),
    Rejected(SdkErrorV1),
    Presentation,
}

impl From<SdkErrorV1> for Failure {
    fn from(error: SdkErrorV1) -> Self {
        Self::Rejected(error)
    }
}

pub type Result<T> = std::result::Result<T, Failure>;

// Presentation order only. No section supplies inputs or authority to another.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    Input,
    Review,
    Coverage,
    Variant,
    Duration,
}

struct FollowUp {
    priority: Priority,
    summary: String,
    step: String,
}

pub struct Report {
    pub text: String,
    pub exit: u8,
    pending: Vec<FollowUp>,
    pub coverage_source: Option<(String, u32)>,
    pub narrative_source: Option<(String, u32)>,
    pub lang: Language,
    pub share: bool,
}

// The caller supplies a fixed role, never the selected path.
fn review_file(role: &str) -> Option<String> {
    let (flag, name) = role.split_once(' ')?;
    let (position, label) = match name {
        "bundle" if flag == "--check" => (0, "審查包"),
        "proposal" => (1, "提案原檔"),
        "snapshot" => (2, "專案快照"),
        "context" => (3, "審查設定檔"),
        _ => return None,
    };
    let slot = position + i32::from(flag == "--check");
    Some(format!(
        "請檢查 {flag} 後面的第 {slot} 個檔案，這裡要放{label}。"
    ))
}

fn conflict_step(rows: &[Value]) -> Option<String> {
    let row = rows.first()?;
    let ids = row["asset_ids"].as_array()?;
    let first = ids.first()?.as_str()?;
    match row["kind"].as_str()? {
        "unknown-asset" => Some(format!("素材清單裡找不到 {first}，請先核對編號。")),
        "required-excluded" => Some(format!("請先確認 {first} 要保留還是排除。")),
        "order-cycle" if ids.len() == 2 => {
            let second = ids[1].as_str()?;
            Some(format!("請先確認 {first} 和 {second} 哪個鏡頭要排在前面。"))
        }
        "order-cycle" if ids.len() > 2 => Some(format!(
            "請從 {first} 開始，逐一核對這 {} 個鏡頭的先後順序。",
            ids.len()
        )),
        _ => None,
    }
}

impl Report {
    pub fn new(lang: Language, share: bool) -> Self {
        let mut report = Self {
            text: String::new(),
            exit: 0,
            pending: Vec::new(),
            coverage_source: None,
            narrative_source: None,
            lang,
            share,
        };
        report.line(lang.text(
            "Execute unavailable · read-only client, no editor connection",
            "無法執行剪輯 · 本工具只能讀取資料，未連接剪輯軟體",
        ));
        report.line(lang.text(
            "Media unverified · Host unobserved · Authority unavailable
No receipt · Readback unavailable · Recovery unavailable",
            "尚未核對媒體檔 · 尚未在剪輯軟體實測 · 尚未取得剪輯授權
沒有執行收據 · 無法讀回結果 · 無法復原剪輯",
        ));
        if share {
            report.line(lang.text(
                "Reasons hidden. Check identifiers before sharing.",
                "已隱藏備註。分享前請再檢查識別碼。",
            ));
        }
        report
    }

    pub fn line(&mut self, text: &str) {
        self.text.push_str(text);
        self.text.push('\n');
    }

    pub fn follow_up(&mut self, priority: Priority, summary: String, step: String) {
        self.pending.push(FollowUp {
            priority,
            summary,
            step,
        });
    }

    pub fn finish(mut self, after_header: usize) -> (String, u8) {
        // Two independently validated sections may reuse unit numbers. This
        // display hint never joins their rows or changes a recommendation.
        if let (Some(picture), Some(script)) = (&self.coverage_source, &self.narrative_source) {
            let note = if picture != script {
                self.lang.text(
                    "Different documents or revisions. Check each unit in its own list.\n",
                    "文件或版本不同。同一個編號可能指不同段落，請分開查兩份清單。\n",
                )
            } else {
                self.lang.text(
                    "Matching labels alone cannot link units. Check the two original exports.\n",
                    "文件編號和版本相同。請再對照兩份原始匯出檔，確認是不是同一段。\n",
                )
            };
            self.text.insert_str(after_header, note);
        }
        // Keep the full list in report order. Break ties by that same order.
        if let Some(first) = self.pending.iter().min_by_key(|item| item.priority) {
            let label = self.lang.text("Next step", "建議先做");
            let title = self.lang.text("Follow-up", "待辦");
            let mut summary = format!("\n{label}  {}\n\n[{title}]\n", first.step);
            for item in self.pending {
                summary.push_str(&format!("  {}\n", item.summary));
            }
            self.text.insert_str(after_header, &summary);
        }
        (self.text, self.exit)
    }

    pub fn usage(&mut self) {
        self.line(self.lang.text(
            "Usage · choose --demo or combine independent sections",
            "用 --demo 看示範，或從下列選項挑出要檢查的項目",
        ));
        self.line("storytelling-handoff [--zh-tw] [--share] (--help | --demo [complete] | ...)");
        self.line(self.lang.text(
            "  Historical walkthroughs · --demo import | --demo lost-reply | --demo readback",
            "  歷史示範 · --demo import | --demo lost-reply | --demo readback",
        ));
        self.line(self.lang.text(
            "  Practice only · --demo owner-conflict",
            "  紙上演練 · --demo owner-conflict",
        ));
        self.line(
            "  --coverage FILE\n  --impact LEDGER CHANGE_ID\n  --narrative FILE\n  --plan REQUEST",
        );
        self.line("  --review PROPOSAL SNAPSHOT CONTEXT [--against PROPOSAL SNAPSHOT CONTEXT]");
        self.line("  --check BUNDLE PROPOSAL SNAPSHOT CONTEXT");
        if let Language::Chinese = self.lang {
            self.line("--review 和 --against 後面依序放提案原檔、專案快照和審查設定檔。");
            self.line("--check 先放審查包，再依序放這三個檔案。");
        }
        self.line(self.lang.text(
            "Select --review or --check once. Use regular files and the exact proposal response. --share hides free-text reasons.",
            "審查時，--review 和 --check 只能選一個。請選一般檔案，提案要用原始回應。加上 --share 可隱藏備註。",
        ));
    }

    pub fn section(&mut self, name: &str, show: impl FnOnce(&mut Self) -> Result<()>) {
        self.line(&format!("\n[{name}]"));
        let start = self.text.len();
        let previous = self.pending.len();
        let Err(error) = show(self) else { return };
        // Never leave a partial result visible after a failed comparison.
        self.text.truncate(start);
        self.pending.truncate(previous);
        // Keep the SDK's order for both the first suggestion and the full list.
        let details = match &error {
            Failure::Rejected(e) if e.code() == "planner.brief_conflict" => e
                .source_details_json()
                .ok()
                .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok()),
            _ => None,
        };
        let rows = details
            .as_ref()
            .and_then(|v| v["conflicts"].as_array())
            .map(Vec::as_slice)
            .unwrap_or_default();
        let step = match &error {
            // The role is supplied by the caller. Never display a local path.
            Failure::Read(role) => match self.lang {
                Language::English => format!("Check the selected {role} file."),
                Language::Chinese => review_file(role)
                    .unwrap_or_else(|| format!("請檢查「{name}」用的是哪個檔案。")),
            },
            Failure::Rejected(e)
                if e.code() == "video_coverage.invalid_shape"
                    && e.path() == Some("$.schema_version") =>
            {
                self.lang
                    .text(
                        "Choose a V1 coverage file. For an N10-06A draft, export it with --emit-v1 first.",
                        "請選 V1 素材對照檔。如果拿到的是 N10-06A 草稿，先用 --emit-v1 匯出。",
                    )
                    .into()
            }
            Failure::Rejected(e) if e.code().ends_with(".unsupported_version") => self
                .lang
                .text(
                    "Keep the original file. Ask for a compatible export without editing the version field.",
                    "保留原檔，請對方重新匯出支援的格式。別自己改版本號。",
                )
                .into(),
            Failure::Rejected(e) if e.code() == "story_review.invalid_proposal_claims" => self
                .lang
                .text(
                    "Check the proposal version and planning claims against the original export.",
                    "請對照原始匯出檔，確認提案版本和選鏡資料。",
                )
                .into(),
            Failure::Rejected(e) if e.code() == "planner.brief_conflict" => match self.lang {
                Language::English => "Resolve the conflicting selections in the brief.".into(),
                Language::Chinese => conflict_step(rows)
                    .unwrap_or_else(|| "選鏡條件互相衝突，請先決定要保留哪一項。".into()),
            },
            Failure::Rejected(e) if e.code() == "review.context_missing_capability" => self
                .lang
                .text(
                    "Ask the editor operator to confirm the required capabilities before review.",
                    "請剪輯人員先確認軟體支援提案所需的功能，再進行審查。",
                )
                .into(),
            Failure::Rejected(e) if e.code() == "story_review.artifact_digest_mismatch" => self
                .lang
                .text("Check the original review bundle.", "請核對最初匯出的審查包。")
                .into(),
            Failure::Presentation => self
                .lang
                .text(
                    "Check the review details before handoff.",
                    "交接前請核對審查明細。",
                )
                .into(),
            Failure::Rejected(_) => match self.lang {
                Language::English => format!("Check the input in [{name}]."),
                Language::Chinese => format!("請核對「{name}」用的資料。"),
            },
        };
        self.follow_up(
            Priority::Input,
            format!("{}  {name}", self.lang.text("Check input", "請檢查輸入")),
            step,
        );
        match error {
            Failure::Read(role) => {
                self.exit = 3;
                self.line(&format!(
                    "{}  {role}",
                    self.lang
                        .text("Cannot read regular file", "無法讀取所選的檔案")
                ));
            }
            Failure::Presentation => {
                self.exit = self.exit.max(1);
                self.line(
                    self.lang
                        .text("Could not display review details", "無法顯示審查明細"),
                );
            }
            Failure::Rejected(error) => {
                self.exit = self.exit.max(1);
                self.line(&format!(
                    "{}  {}",
                    self.lang.text("Rejected", "這份資料無法使用"),
                    error.operation()
                ));
                match error.path() {
                    Some(path) => self.line(&format!("{}  {path}", error.code())),
                    None => self.line(error.code()),
                }
                if error.code() == "planner.brief_conflict" {
                    self.conflicts(rows);
                }
            }
        }
    }

    fn conflicts(&mut self, rows: &[Value]) {
        self.line(self.lang.text(
            "Reconcile the brief's conflicting selections before planning again.",
            "請先處理下列衝突，再重新選鏡頭。",
        ));
        // Show only typed SDK conflict identifiers, never input JSON or free-form errors.
        for row in rows {
            if let (Some(kind), Some(path), Some(ids)) = (
                row["kind"].as_str(),
                row["path"].as_str(),
                row["asset_ids"].as_array(),
            ) {
                let assets = ids
                    .iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(", ");
                self.line(&format!("  {kind}  {assets}  {path}"));
                if let Language::Chinese = self.lang {
                    self.line(match kind {
                        "unknown-asset" => "    請對照素材清單，確認編號是否正確。",
                        "required-excluded" => "    這段素材同時出現在必選和排除清單裡。",
                        "order-cycle" => "    照這個順序排，最後又得繞回第一個鏡頭。",
                        _ => continue,
                    });
                }
            }
        }
    }
}
