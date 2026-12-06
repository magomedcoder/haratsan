use crate::model::{SecurityReport, Severity};
use haratsan_core::i18n::{self, Msg};

pub fn render_text(report: &SecurityReport) -> String {
    let mut out = String::new();
    out.push_str(&i18n::tr(
        Msg::SecScanSummary,
        &[
            ("n", &report.findings.len().to_string()),
            ("pack", "rule_pack"),
            ("version", &report.rule_pack_version),
        ],
    ));
    out.push('\n');
    for (sev, n) in report.counts_by_severity() {
        if n > 0 {
            out.push_str(&format!("  {}: {n}\n", sev.as_str()));
        }
    }
    for f in &report.findings {
        out.push_str(&format!(
            "[{}] {} {} {}:{} - {}\n",
            f.severity.as_str(),
            f.id,
            f.rule_id,
            f.path.display(),
            f.start_line,
            f.title
        ));
    }
    for n in &report.notes {
        out.push_str(&i18n::tr(Msg::SecNoteLine, &[("note", n)]));
        out.push('\n');
    }
    out
}

pub fn exit_code(report: &SecurityReport, fail_on: Severity) -> u8 {
    if report.above(fail_on).next().is_some() {
        2
    } else {
        0
    }
}
