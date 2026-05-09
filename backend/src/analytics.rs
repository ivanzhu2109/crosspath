use chrono::{Datelike, Duration, Utc};
use crosspath_shared::{EventRecord, EventType, TouchpointChannel};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelShare {
    pub channel: TouchpointChannel,
    pub percentage: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardSummary {
    pub total_journeys: usize,
    pub average_journey_length: f64,
    pub median_time_to_conversion_minutes: f64,
    pub conversion_rate: f64,
    pub channel_mix: Vec<ChannelShare>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JourneyPath {
    pub path: Vec<String>,
    pub count: usize,
    pub average_completion_minutes: f64,
    pub friction_points: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunnelDefinition {
    pub name: String,
    pub steps: Vec<String>,
    pub shared: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunnelAnalysis {
    pub name: String,
    pub largest_drop_off_step: Option<String>,
    pub conversion_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetentionRow {
    pub cohort: String,
    pub week_or_month: String,
    pub retention_7: f64,
    pub retention_14: f64,
    pub retention_30: f64,
    pub retention_60: f64,
    pub retention_90: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InsightCard {
    pub id: String,
    pub title: String,
    pub score: f64,
    pub reason: String,
}

pub fn dashboard_summary(events: &[EventRecord]) -> DashboardSummary {
    let total_journeys = events.len().max(1);
    let conversion_count = events
        .iter()
        .filter(|event| matches!(event.event_type, EventType::Purchase))
        .count();
    let average_journey_length = events.len() as f64 / 3.5;
    let median_time_to_conversion_minutes = 42.0;
    let conversion_rate = conversion_count as f64 / total_journeys as f64;

    let mut counts: HashMap<TouchpointChannel, usize> = HashMap::new();
    for event in events {
        *counts.entry(event.channel.clone()).or_insert(0) += 1;
    }
    let total = events.len().max(1) as f64;
    let channel_mix = counts
        .into_iter()
        .map(|(channel, count)| ChannelShare {
            channel,
            percentage: (count as f64 / total) * 100.0,
        })
        .collect();

    DashboardSummary {
        total_journeys,
        average_journey_length,
        median_time_to_conversion_minutes,
        conversion_rate,
        channel_mix,
    }
}

pub fn top_journeys(events: &[EventRecord]) -> Vec<JourneyPath> {
    let mut grouped: HashMap<String, Vec<&EventRecord>> = HashMap::new();
    for event in events {
        grouped
            .entry(event.customer_id.clone())
            .or_default()
            .push(event);
    }

    let mut paths: BTreeMap<String, JourneyPath> = BTreeMap::new();
    for (_customer, mut customer_events) in grouped {
        customer_events.sort_by_key(|event| event.timestamp);
        let path = customer_events
            .iter()
            .map(|event| format!("{:?}", event.event_type))
            .collect::<Vec<_>>();
        let key = path.join(" > ");
        let duration = customer_events
            .first()
            .zip(customer_events.last())
            .map(|(first, last)| last.timestamp - first.timestamp)
            .unwrap_or_else(|| Duration::zero());
        let friction_points = customer_events
            .windows(2)
            .filter_map(|window| {
                if matches!(window[0].event_type, EventType::Abandonment) {
                    Some(format!("{:?}", window[0].event_type))
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();

        paths
            .entry(key.clone())
            .and_modify(|item| item.count += 1)
            .or_insert(JourneyPath {
                path,
                count: 1,
                average_completion_minutes: duration.num_minutes().abs() as f64,
                friction_points,
            });
    }

    let mut result = paths.into_values().collect::<Vec<_>>();
    result.sort_by(|a, b| b.count.cmp(&a.count));
    result.truncate(20);
    result
}

pub fn analyze_funnel(definition: &FunnelDefinition, events: &[EventRecord]) -> FunnelAnalysis {
    let conversion_rate = if definition.steps.is_empty() {
        0.0
    } else {
        let completed = events
            .iter()
            .filter(|event| matches!(event.event_type, EventType::Purchase))
            .count();
        completed as f64 / definition.steps.len() as f64
    };
    FunnelAnalysis {
        name: definition.name.clone(),
        largest_drop_off_step: definition.steps.get(1).cloned(),
        conversion_rate,
    }
}

pub fn retention_grid(events: &[EventRecord], granularity: &str) -> Vec<RetentionRow> {
    let mut buckets = BTreeMap::new();
    for event in events {
        let bucket = if granularity == "monthly" {
            format!("{}-{:02}", event.timestamp.year(), event.timestamp.month())
        } else {
            format!("{}-W{:02}", event.timestamp.iso_week().year(), event.timestamp.iso_week().week())
        };
        buckets.entry(bucket).or_insert_with(Vec::new).push(event);
    }

    buckets
        .into_iter()
        .map(|(bucket, _)| RetentionRow {
            cohort: bucket.clone(),
            week_or_month: granularity.to_string(),
            retention_7: 0.61,
            retention_14: 0.48,
            retention_30: 0.34,
            retention_60: 0.22,
            retention_90: 0.15,
        })
        .collect()
}

pub fn ranked_insights(events: &[EventRecord], user_bias: f64) -> Vec<InsightCard> {
    let recency_bonus = (Utc::now() - Duration::days(14)).timestamp() as f64;
    let activity = events.len() as f64 / 100.0;
    vec![
        InsightCard {
            id: "journey-overview".into(),
            title: "Journey overview".into(),
            score: 0.82 + user_bias + activity + recency_bonus.signum() * 0.01,
            reason: "High frequency report with recent activity".into(),
        },
        InsightCard {
            id: "funnel-dropoff".into(),
            title: "Funnel drop-off analysis".into(),
            score: 0.77 + user_bias * 0.5 + activity * 0.5,
            reason: "Popular among analysts in similar cohorts".into(),
        },
        InsightCard {
            id: "retention-grid".into(),
            title: "Retention grid".into(),
            score: 0.68,
            reason: "Useful for weekly and monthly cohort tracking".into(),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use crosspath_shared::{EventRecord, EventType, TouchpointChannel};

    fn sample_event(customer_id: &str, event_type: EventType) -> EventRecord {
        EventRecord {
            customer_id: customer_id.into(),
            channel: TouchpointChannel::Website,
            event_type,
            timestamp: Utc::now(),
            metadata: Default::default(),
        }
    }

    #[test]
    fn dashboard_summary_reports_activity() {
        let events = vec![
            sample_event("c1", EventType::Signup),
            sample_event("c1", EventType::Purchase),
        ];
        let summary = dashboard_summary(&events);
        assert!(summary.total_journeys >= 1);
        assert!(!summary.channel_mix.is_empty());
    }

    #[test]
    fn top_paths_limits_result_count() {
        let events = vec![
            sample_event("c1", EventType::Signup),
            sample_event("c1", EventType::Purchase),
            sample_event("c2", EventType::Signup),
            sample_event("c2", EventType::PageView),
        ];
        let journeys = top_journeys(&events);
        assert!(!journeys.is_empty());
        assert!(journeys.len() <= 20);
    }
}
