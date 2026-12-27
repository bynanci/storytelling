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
            "合成示範 · 粗剪交接",
        ));
    }
    report.line(tr(
        "Independent inputs. A separate plan or review cannot resolve missing footage.",
        "各區輸入獨立。其他提案或審查無法補齊缺少的素材。",
    ));
    let after_header = report.text.len();
    if let Some(file) = selection.coverage {
        report.section(tr("Declared coverage", "素材對應聲明"), |r| {
            views::coverage(r, &file.document("coverage")?)
        });
    }
    if let Some((ledger, id)) = selection.impact {
        report.section(tr("Direct change impact", "修訂的直接影響"), |r| {
            views::impact(r, &ledger.document("ledger")?, id)
        });
    }
    if let Some(file) = selection.narrative {
        report.section(tr("Source references", "故事來源"), |r| {
            views::narrative(r, &file.document("narrative")?)
        });
    }
    if let Some(file) = selection.plan {
        report.section(
            tr("Independent planner request", "獨立規劃請求"),
            |r| views::plan(r, &file.document("request")?),
        );
    }
    if let Some(original) = selection.review {
        report.section(
            tr("Selected proposal review", "選定提案的審查"),
            |r| review::prepare(r, original, selection.against),
        );
    }
    if let Some((bundle, current)) = selection.check {
        report.section(tr("Supplied review bundle", "既有審查包"), |r| {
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
