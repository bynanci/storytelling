// SPDX-License-Identifier: MIT
//! Inspect one explicit selection, with no persistence or host callbacks.
#[path = "../../input.rs"]
mod input;
mod report;
mod review;
mod selection;
mod views;
mod walkthrough;

use report::{Language, Report};
use selection::Selection;
use std::io::Write;
use std::process::ExitCode;

fn run() -> (String, u8) {
    let mut argv = std::env::args_os().skip(1).peekable();
    let lang = if argv.next_if(|arg| arg == "--zh-tw").is_some() {
        Language::Chinese
    } else {
        Language::English
    };
    let share = argv.next_if(|arg| arg == "--share").is_some();
    let args: Vec<_> = argv.collect();
    let mut report = Report::new(lang, share);
    if let Some(lesson) = walkthrough::Walkthrough::parse(&args) {
        return lesson.show(report);
    }
    let tr = |en, zh| lang.text(en, zh);
    let Some(selection) = Selection::parse(&args) else {
        let help = args.len() == 1 && args[0] == "--help";
        report.usage();
        return (report.text, if help { 0 } else { 2 });
    };
    if selection.demo {
        report.line(tr(
            "Synthetic walkthrough · rough cut handoff",
            "粗剪交接示範 · 使用模擬資料",
        ));
    }
    report.line(tr(
        "Independent inputs. A separate plan or review cannot resolve missing footage.",
        "各區分開檢查。其他提案和審查結果都不能補上這裡缺的畫面。",
    ));
    let after_header = report.text.len();
    if let Some(file) = selection.coverage {
        report.section(tr("Declared coverage", "段落與素材對照"), |r| {
            views::coverage(r, &file.document("coverage")?)
        });
    }
    if let Some((ledger, id)) = selection.impact {
        report.section(
            tr("Direct change impact", "這次修改直接影響哪些版本"),
            |r| views::impact(r, &ledger.document("ledger")?, id),
        );
    }
    if let Some(file) = selection.narrative {
        report.section(tr("Source references", "各段引用的來源"), |r| {
            views::narrative(r, &file.document("narrative")?)
        });
    }
    if let Some(file) = selection.plan {
        report.section(
            tr("Independent planner request", "單獨檢查選鏡需求"),
            |r| views::plan(r, &file.document("request")?),
        );
    }
    if let Some(original) = selection.review {
        report.section(
            tr("Selected proposal review", "這份提案的審查結果"),
            |r| review::prepare(r, original, selection.against),
        );
    }
    if let Some((bundle, current)) = selection.check {
        report.section(tr("Supplied review bundle", "先前的審查包"), |r| {
            review::check(r, bundle, current)
        });
    }
    report.finish(after_header)
}

fn main() -> ExitCode {
    let (text, exit) = run();
    let mut stdout = std::io::stdout().lock();
    match stdout
        .write_all(text.as_bytes())
        .and_then(|()| stdout.flush())
    {
        Ok(()) => ExitCode::from(exit),
        Err(_) => ExitCode::from(3),
    }
}
