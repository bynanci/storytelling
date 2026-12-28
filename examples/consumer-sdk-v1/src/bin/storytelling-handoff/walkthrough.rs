// SPDX-License-Identifier: MIT
//! Fixed historical lessons and a separate practice case. No project or journal input.
//! The handoff process tests compare these details with the archived evidence.
use crate::report::{Priority, Report};
use std::ffi::OsString;

pub enum Walkthrough {
    Import,
    LostReply,
    Readback,
    OwnerConflict,
}

impl Walkthrough {
    pub fn parse(args: &[OsString]) -> Option<Self> {
        let [flag, name] = args else {
            return None;
        };
        if flag != "--demo" {
            return None;
        }
        match name.to_str()? {
            "import" => Some(Self::Import),
            "lost-reply" => Some(Self::LostReply),
            "readback" => Some(Self::Readback),
            "owner-conflict" => Some(Self::OwnerConflict),
            _ => None,
        }
    }

    pub fn show(self, mut report: Report) -> (String, u8) {
        let language = report.lang;
        let tr = |en, zh| language.text(en, zh);
        if matches!(self, Self::OwnerConflict) {
            report.line(tr(
                "Practice only · No live ownership check · No edit ran",
                "紙上演練 · 尚未確認目前由誰負責寫入 · 本次沒有執行剪輯",
            ));
        } else {
            report.line(tr(
                "Historical walkthrough · synthetic inputs · No edit ran in this session",
                "歷史示範 · 使用模擬資料 · 本次沒有執行剪輯",
            ));
            report.line(tr(
                "FilmCraft 0.18.0 · Linux · picture only · 25/1 fps",
                "FilmCraft 0.18.0 · Linux · 僅含畫面 · 25/1 fps",
            ));
        }
        let after_header = report.text.len();
        match self {
            Self::OwnerConflict => {
                report.line(tr(
                    "\n[New request] A second editor uses another name for the same project.",
                    "\n[新請求] 第二位剪輯師換了個名稱，開的還是同一專案。",
                ));
                report.line("EX13 · rejected · execution.writer_conflict");
                report.line(tr(
                    "The refusal applies only to the second request.",
                    "這次遭拒的是第二筆請求。",
                ));
                report.line(tr(
                    "\n[Earlier attempt] A restart or new approval cannot settle a missing reply.",
                    "\n[第一筆匯入] 即使重啟程式或重新核准，還是無法確定第一筆有沒有匯入。",
                ));
                report.line("EX14 · unknown · execution.unknown_outcome");
                let summary = tr(
                    "Keep the project isolated until the earlier attempt is reconciled.",
                    "還沒查清楚第一筆匯入的結果，請讓專案維持隔離。",
                );
                let step = tr(
                    "Do not resend. Ask the current owner to check the original attempt.",
                    "不要重送。請目前負責寫入的人核對第一筆匯入的紀錄。",
                );
                report.follow_up(Priority::Review, summary.into(), step.into());
            }
            Self::Import => {
                report.line(tr("\n[M1-03 · Successful import]", "\n[M1-03 · 匯入成功]"));
                report.line(tr(
                    "The saved project reopened with all 3 clips in order.",
                    "在剪輯軟體裡儲存並重新開啟隔離專案後，3 段素材的順序沒變。",
                ));
                report.line(tr(
                    "Preview · 45 frames at 192×108 · 20 red, 5 blue, 20 green",
                    "預覽 · 45 格，192×108 · 紅 20 格、藍 5 格、綠 20 格",
                ));
                report.line(tr(
                    "The lost-reply walkthrough uses a different project.",
                    "回覆遺失的示範使用另一個專案。",
                ));
            }
            Self::LostReply | Self::Readback => {
                report.line(tr("\n[M3-03 · Lost reply]", "\n[M3-03 · 回覆遺失]"));
                report.line("m3-03-import-proposal-a");
                report.line(tr(
                    "One attempt. The host exited successfully. The test withheld the reply.",
                    "只送出 1 次匯入。剪輯程式正常結束，測試時刻意攔下了回覆。",
                ));
                report.line(tr(
                    "Before readback · outcome_unknown · A missing reply does not prove failure.",
                    "讀回前 · outcome_unknown · 沒收到回覆，還不知道匯入有沒有成功。",
                ));
                if matches!(self, Self::LostReply) {
                    let summary = tr(
                        "The original import may already be present.",
                        "剛才那一筆可能已經匯入了。",
                    );
                    let step = tr(
                        "Do not resend. Use --demo readback to inspect the saved observation.",
                        "不要重送。請用 --demo readback 查看當時讀回的結果。",
                    );
                    report.follow_up(Priority::Review, summary.into(), step.into());
                } else {
                    report.line(tr(
                        "After readback · applied_observed · 1 clip online, 25 frames",
                        "讀回後 · applied_observed · 已連結 1 段素材，共 25 格",
                    ));
                    report.line(tr("Readback event SHA-256", "讀回時記下的 SHA-256"));
                    report.line("aa0af3eb475f6fc7b54b161e3f1d4151c9f09adcd77129a97a1b131e2b5cd6c3");
                    report.line(tr(
                        "Retries 0 · Undo 0 · Late reply rejected",
                        "重試 0 次 · 復原剪輯 0 次 · 已拒絕晚到的回覆",
                    ));
                    report.line(tr(
                        "This observation belongs only to the recorded attempt. Do not resend.",
                        "這份紀錄只適用於當時那一筆。不要重送。",
                    ));
                }
            }
        }
        report.finish(after_header)
    }
}
