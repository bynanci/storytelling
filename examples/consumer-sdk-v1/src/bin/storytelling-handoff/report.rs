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
            "無法執行 · 唯讀工具，未連接剪輯軟體",
        ));
        report.line(lang.text(
            "Media unverified · Host unobserved · Authority unavailable
No receipt · Readback unavailable · Recovery unavailable",
            "媒體未驗證 · 主機未實測 · 無操作授權
無執行收據 · 無法回讀 · 無復原功能",
        ));
        if share {
            report.line(lang.text(
                "Reasons hidden. Check identifiers before sharing.",
                "已隱藏原因。分享前請檢查識別碼。",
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
                    "文件或版本不同。請分別對照兩份清單，同編號可能是不同段落。\n",
                )
            } else {
                self.lang.text(
                    "Matching labels alone cannot link units. Check the two original exports.\n",
                    "文件與版本標示相同。請核對兩份原始匯出檔，別只靠編號配對。\n",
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
            "用法 · 選 --demo 示範，或組合下列獨立區段",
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
        self.line(self.lang.text(
            "Select --review or --check once. Use regular files and the exact proposal response. --share hides free-text reasons.",
            "審查請擇一使用 --review 或 --check。只接受一般檔案，提案須為原始回應。--share 隱藏自由填寫的原因。",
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
        let step = match &error {
            // The role is supplied by the caller. Never display a local path.
            Failure::Read(role) => match self.lang {
                Language::English => format!("Check the selected {role} file."),
                Language::Chinese if role.starts_with("--") => format!("檢查 {role} 選取的檔案。"),
                Language::Chinese => format!("檢查「{name}」選取的檔案。"),
            },
            Failure::Rejected(e) if e.code().ends_with(".unsupported_version") => self
                .lang
                .text(
                    "Keep the original file. Ask for a compatible export without editing the version field.",
                    "保留原檔，請對方匯出相容格式，勿自行修改版本欄位。",
                )
                .into(),
            Failure::Rejected(e) if e.code() == "story_review.invalid_proposal_claims" => self
                .lang
                .text(
                    "Check the proposal version and planning claims against the original export.",
                    "請對照原始匯出檔，核對提案版本與規劃聲明。",
                )
                .into(),
            Failure::Rejected(e) if e.code() == "planner.brief_conflict" => self
                .lang
                .text(
                    "Resolve the conflicting selections in the brief.",
                    "釐清規劃要求中互相衝突的選項。",
                )
                .into(),
            Failure::Rejected(e) if e.code() == "review.context_missing_capability" => self
                .lang
                .text(
                    "Ask the editor operator to confirm the required capabilities before review.",
                    "請剪輯人員先確認軟體支援提案所需的功能，再進行審查。",
                )
                .into(),
            Failure::Rejected(e) if e.code() == "story_review.artifact_digest_mismatch" => self
                .lang
                .text("Check the original review bundle.", "核對原始審查包。")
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
                Language::Chinese => format!("檢查「{name}」的輸入。"),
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
                        .text("Cannot read regular file", "無法讀取一般檔案")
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
                    self.lang.text("Rejected", "輸入遭拒"),
                    error.operation()
                ));
                match error.path() {
                    Some(path) => self.line(&format!("{}  {path}", error.code())),
                    None => self.line(error.code()),
                }
                if error.code() == "planner.brief_conflict" {
                    self.conflicts(&error);
                }
            }
        }
    }

    fn conflicts(&mut self, error: &SdkErrorV1) {
        self.line(self.lang.text(
            "Reconcile the brief's conflicting selections before planning again.",
            "先確認規劃要求中互相衝突的選取條件，再重新規劃。",
        ));
        // Show only typed SDK conflict identifiers, never input JSON or free-form errors.
        if let Ok(bytes) = error.source_details_json()
            && let Ok(details) = serde_json::from_slice::<Value>(&bytes)
            && let Some(rows) = details["conflicts"].as_array()
        {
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
                }
            }
        }
    }
}
