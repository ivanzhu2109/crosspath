use chrono::Utc;
use crosspath_shared::{fingerprint, row_to_event, validate_event, EventRecord, ImportRow};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportRequest {
    pub source: String,
    pub rows: Vec<ImportRow>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportReport {
    pub source: String,
    pub accepted: usize,
    pub rejected: usize,
    pub error_report_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportOutcome {
    pub report: ImportReport,
    pub accepted_events: Vec<EventRecord>,
    pub rejected_rows: Vec<(usize, Vec<String>)>,
}

pub fn process_import(request: ImportRequest) -> ImportOutcome {
    let mut accepted_events = Vec::new();
    let mut rejected_rows = Vec::new();
    let mut seen = HashSet::new();
    let mut last_fingerprint_at = std::collections::HashMap::new();

    for (idx, row) in request.rows.into_iter().enumerate() {
        let mut issues = validate_event(&row)
            .into_iter()
            .map(|issue| issue.message)
            .collect::<Vec<_>>();

        if let Some(event) = row_to_event(row) {
            let fp = fingerprint(&event);
            let now = Utc::now();
            let recent = last_fingerprint_at
                .get(&fp)
                .map(|ts| now.signed_duration_since(*ts).num_milliseconds() <= 500)
                .unwrap_or(false);
            if seen.contains(&fp) || recent {
                issues.push("duplicate event fingerprint".into());
            }
            if issues.is_empty() {
                seen.insert(fp);
                last_fingerprint_at.insert(fp, now);
                accepted_events.push(event);
            } else {
                rejected_rows.push((idx + 1, issues));
            }
        } else {
            issues.push("missing required fields".into());
            rejected_rows.push((idx + 1, issues));
        }
    }

    let report = ImportReport {
        source: request.source,
        accepted: accepted_events.len(),
        rejected: rejected_rows.len(),
        error_report_url: if rejected_rows.is_empty() {
            None
        } else {
            Some("/api/imports/errors/latest".into())
        },
    };

    ImportOutcome {
        report,
        accepted_events,
        rejected_rows,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use crosspath_shared::{EventType, TouchpointChannel};

    #[test]
    fn rejects_rows_without_required_fields() {
        let outcome = process_import(ImportRequest {
            source: "csv".into(),
            rows: vec![ImportRow {
                customer_id: None,
                channel: Some(TouchpointChannel::Website),
                event_type: Some(EventType::Signup),
                timestamp: Some(Utc::now()),
                metadata: None,
            }],
        });
        assert_eq!(outcome.report.accepted, 0);
        assert_eq!(outcome.report.rejected, 1);
    }
}
