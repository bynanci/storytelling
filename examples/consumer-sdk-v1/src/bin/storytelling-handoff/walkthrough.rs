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
                "紙上演練 · 未查核實際持有人 · 本次沒有執行剪輯",
            ));
        } else {
            report.line(tr(
                "Historical walkthrough · synthetic inputs · No edit ran in this session",
                "歷史示範 · 合成資料 · 本次沒有執行剪輯",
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
                    "\n[新請求] 第二位剪輯師改用同一專案的另一個名稱。",
                ));
                report.line("EX13 · rejected · execution.writer_conflict");
                report.line(tr(
                    "The refusal applies only to the second request.",
                    "只有第二筆請求遭拒。",
                ));
                report.line(tr(
                    "\n[Earlier attempt] A restart or new approval cannot settle a missing reply.",
                    "\n[先前嘗試] 重啟或重新核准都不能補上遺失的回覆。",
                ));
                report.line("EX14 · unknown · execution.unknown_outcome");
                let summary = tr(
                    "Keep the project isolated until the earlier attempt is reconciled.",
                    "原始嘗試的結果釐清前，請保持專案隔離。",
                );
                let step = tr(
                    "Do not resend. Ask the current owner to check the original attempt.",
                    "不要重送。請目前的持有人查核原始嘗試。",
                );
                report.follow_up(Priority::Review, summary.into(), step.into());
            }
            Self::Import => {
                report.line(tr("\n[M1-03 · Successful import]", "\n[M1-03 · 匯入成功]"));
                report.line(tr(
                    "The saved project reopened with all 3 clips in order.",
                    "剪輯器儲存並重新開啟隔離專案，3 段素材的順序都相同。",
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
                    "匯入嘗試 1 次。主機已成功退出，但測試刻意攔下回覆。",
                ));
                report.line(tr(
                    "Before readback · outcome_unknown · A missing reply does not prove failure.",
                    "回讀前 · outcome_unknown · 沒收到回覆，無法判定剪輯失敗。",
                ));
                if matches!(self, Self::LostReply) {
                    let summary = tr(
                        "The original import may already be present.",
                        "原先的匯入可能已經生效。",
                    );
                    let step = tr(
                        "Do not resend. Use --demo readback to inspect the saved observation.",
                        "不要重送。用 --demo readback 查看當時的回讀紀錄。",
                    );
                    report.follow_up(Priority::Review, summary.into(), step.into());
                } else {
                    report.line(tr(
                        "After readback · applied_observed · 1 clip online, 25 frames",
                        "回讀後 · applied_observed · 1 段素材在線，共 25 格",
                    ));
                    report.line(tr("Readback event SHA-256", "回讀事件所記錄的 SHA-256"));
                    report.line("aa0af3eb475f6fc7b54b161e3f1d4151c9f09adcd77129a97a1b131e2b5cd6c3");
                    report.line(tr(
                        "Retries 0 · Undo 0 · Late reply rejected",
                        "重試 0 次 · 復原剪輯 0 次 · 拒絕遲到回覆",
                    ));
                    report.line(tr(
                        "This observation belongs only to the recorded attempt. Do not resend.",
                        "這份觀察僅適用於當時的嘗試。不要重送。",
                    ));
                }
            }
        }
        report.finish(after_header)
    }
}
