use crate::Failed;
use serde_json::Value;
use time::{Date, OffsetDateTime, Time, UtcDateTime, format_description::well_known::Rfc3339};

pub const QUERY: &str = "/api/v1/analytics/query";

pub struct Days {
    first: Date,
    last: Date,
}

impl Days {
    pub fn note(&self, now_ms: u64) -> String {
        let first = self.first.midnight().as_utc().unix_timestamp_nanos();
        let last = self
            .last
            .with_time(Time::MAX)
            .as_utc()
            .unix_timestamp_nanos();
        let today = if (first..=last).contains(&(i128::from(now_ms) * 1_000_000)) {
            "included so far"
        } else {
            "excluded"
        };
        format!(
            "Requested whole UTC days from {} through {} UTC, today {today}.",
            self.first, self.last
        )
    }
}

fn bound(range: &Value, name: &str) -> Result<UtcDateTime, Failed> {
    let want = || {
        format!("--time-range {name} needs a UTC date or a timestamp such as 2026-12-21T00:00:00Z")
    };
    let text = range[name].as_str().ok_or_else(want)?;
    let midnight;
    let timestamp = if text.len() == 10 {
        midnight = format!("{text}T00:00:00Z");
        &midnight
    } else {
        text
    };
    OffsetDateTime::parse(timestamp, &Rfc3339)
        .map_err(|error| Failed::words(format!("{}: {error}", want())))?
        .checked_to_utc()
        .ok_or_else(|| Failed::words(format!("--time-range {name} is outside the UTC date range")))
}

pub fn round(body: &mut Value) -> Result<Option<Days>, Failed> {
    if body.get("granularity").is_some()
        || body.get("classifier_dimensions").is_some()
        || !body["metrics"].as_array().is_some_and(|metrics| {
            metrics
                .iter()
                .any(|metric| metric == "total_usage" || metric == "credits_usage")
        })
        || !body["dimensions"].as_array().is_some_and(|dims| {
            !dims.is_empty()
                && dims
                    .iter()
                    .all(|d| matches!(d.as_str(), Some("user" | "api_key_id" | "model")))
        })
    {
        return Ok(None);
    }
    let Some(range) = body.get_mut("time_range") else {
        return Ok(None);
    };
    let start = bound(range, "start")?;
    let end = bound(range, "end")?;
    if start >= end {
        return Err("--time-range needs a start earlier than its end".into());
    }
    let first = start.date();
    let until = if end.time() == Time::MIDNIGHT {
        end.date()
    } else {
        end.date()
            .next_day()
            .ok_or("--time-range needs an earlier end")?
    };
    let last = until
        .previous_day()
        .ok_or("--time-range needs a later end")?;
    range["start"] = format!("{first}T00:00:00Z").into();
    range["end"] = format!("{until}T00:00:00Z").into();
    Ok(Some(Days { first, last }))
}
