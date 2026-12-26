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

pub struct Report {
    pub text: String,
    pub exit: u8,
    pending: Vec<String>,
    pub lang: Language,
    pub share: bool,
}

impl Report {
    pub fn new(lang: Language, share: bool) -> Self {
        let mut report = Self {
            text: String::new(),
            exit: 0,
            pending: Vec::new(),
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

    pub fn follow_up(&mut self, line: String) {
        self.pending.push(line);
    }

    pub fn finish(mut self, after_header: usize) -> (String, u8) {
        if !self.pending.is_empty() {
            let title = self.lang.text("Follow-up", "待辦");
            let summary = format!("\n[{title}]\n  {}\n", self.pending.join("\n  "));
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
        self.follow_up(format!(
            "{}  {name}",
            self.lang.text("Check input", "請檢查輸入")
        ));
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
