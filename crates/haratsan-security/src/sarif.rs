use crate::model::{Finding, SecurityReport, Severity};
use serde_json::{Value, json};

pub fn render_sarif(report: &SecurityReport) -> String {
    let rules: Vec<Value> = report
        .findings
        .iter()
        .map(|f| f.rule_id.clone())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .map(|id| json!({ "id": id, "name": id }))
        .collect();
    let results: Vec<Value> = report.findings.iter().map(finding_result).collect();
    let doc = json!({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [{
            "tool": {
                "driver": {
                    "name": "haratsan-security",
                    "version": report.rule_pack_version,
                    "rules": rules
                }
            },
            "results": results
        }]
    });
    serde_json::to_string_pretty(&doc).unwrap_or_else(|_| "{}".into())
}

fn finding_result(f: &Finding) -> Value {
    json!({
        "ruleId": f.rule_id,
        "level": sarif_level(f.severity),
        "message": { "text": format!("{}: {}", f.title, f.detail) },
        "locations": [{
            "physicalLocation": {
                "artifactLocation": { "uri": f.path.to_string_lossy() },
                "region": {
                    "startLine": f.start_line.max(1),
                    "endLine": f.end_line.max(f.start_line).max(1)
                }
            }
        }]
    })
}

fn sarif_level(sev: Severity) -> &'static str {
    match sev {
        Severity::Critical | Severity::High => "error",
        Severity::Medium => "warning",
        Severity::Low | Severity::Info => "note",
    }
}

pub fn render_github(report: &SecurityReport) -> String {
    let mut out = String::new();
    for f in &report.findings {
        let cmd = match f.severity {
            Severity::Critical | Severity::High => "error",
            Severity::Medium => "warning",
            Severity::Low | Severity::Info => "notice",
        };
        let file = f.path.to_string_lossy().replace(',', "%2C");
        let title = f.title.replace('\n', " ");
        out.push_str(&format!(
            "::{cmd} file={file},line={},title={}::{}\n",
            f.start_line.max(1),
            title,
            f.detail.replace('\n', " ")
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{FixHint, PatchStrategy};
    use std::path::PathBuf;

    fn sample() -> SecurityReport {
        SecurityReport {
            root: PathBuf::from("."),
            rule_pack_version: "test".into(),
            deep: false,
            notes: vec![],
            findings: vec![Finding {
                id: "F-0001".into(),
                rule_id: "sec.python.rce.os_system".into(),
                severity: Severity::High,
                category: "rce".into(),
                title: "os.system".into(),
                detail: "shell".into(),
                path: PathBuf::from("src/app.py"),
                start_line: 2,
                end_line: 2,
                symbol: None,
                snippet: None,
                evidence: String::new(),
                confidence: 0.9,
                cwe: vec![],
                owasp: vec![],
                fix: FixHint {
                    summary: "use subprocess".into(),
                    strategy: PatchStrategy::Sanitize,
                    template_id: None,
                },
            }],
        }
    }

    #[test]
    fn sarif_has_rule_and_location() {
        let text = render_sarif(&sample());
        assert!(text.contains("\"version\": \"2.1.0\""));
        assert!(text.contains("sec.python.rce.os_system"));
        assert!(text.contains("src/app.py"));
    }

    #[test]
    fn github_annotation_line() {
        let text = render_github(&sample());
        assert!(text.contains("::error file=src/app.py,line=2"));
    }
}
