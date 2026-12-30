use crate::table::{Operation, Turn};
use serde_json::{Value, json};

pub enum Answer {
    Json(Value),
    Text { media: String, text: String },
    Bytes { media: String, bytes: Vec<u8> },
}

impl Answer {
    pub fn read(media: &str, bytes: Vec<u8>) -> Self {
        let media = media
            .split(';')
            .next()
            .unwrap_or_default()
            .trim()
            .to_lowercase();
        let says = |what: &str| media.contains(what);
        if bytes.is_empty() {
            return Self::Json(Value::Null);
        }
        if (media.is_empty() || says("json"))
            && let Ok(value) = serde_json::from_slice(&bytes)
        {
            return Self::Json(value);
        }
        if media.is_empty() || says("json") || media.starts_with("text/") {
            return match String::from_utf8(bytes) {
                Ok(text) => Self::Text { media, text },
                Err(error) => Self::Bytes {
                    media,
                    bytes: error.into_bytes(),
                },
            };
        }
        Self::Bytes { media, bytes }
    }

    pub fn events(&self) -> Vec<Value> {
        match self {
            Self::Text { media, text } if media == "text/event-stream" => text
                .lines()
                .filter_map(|line| line.strip_prefix("data:"))
                .map(str::trim)
                .filter(|line| *line != "[DONE]")
                .map(|line| serde_json::from_str(line).unwrap_or_else(|_| Value::from(line)))
                .collect(),
            _ => Vec::new(),
        }
    }

    pub fn print(&self, one_line: bool) -> Vec<u8> {
        match self {
            Self::Json(value) if one_line => format!("{value}\n").into_bytes(),
            Self::Json(value) => format!("{value:#}\n").into_bytes(),
            Self::Text { media, text } if one_line => {
                let events = self.events();
                let said = if events.is_empty() {
                    json!({"content_type": media, "text": text})
                } else {
                    json!({"content_type": media, "events": events})
                };
                format!("{said}\n").into_bytes()
            }
            Self::Text { text, .. } => text.clone().into_bytes(),
            Self::Bytes { bytes, .. } => bytes.clone(),
        }
    }
}

pub fn notes(
    operation: &Operation,
    value: &Value,
    asked: &[(String, String)],
    one_page: bool,
) -> Vec<String> {
    let mut notes = Vec::new();
    let gave = |name: &str| {
        asked
            .iter()
            .find(|(known, _)| known == name)
            .map(|(_, text)| &**text)
    };
    if one_page
        && let (Some(turns), Some(here)) = (operation.turns, value["data"].as_array().map(Vec::len))
        && let Some((name, next)) = next(turns, value, asked, here)
    {
        let total = value["total_count"].as_u64();
        let of = total
            .map(|total| format!(" of {total}"))
            .unwrap_or_default();
        // keys list gives no total, so a full page is the only sign of another.
        let sure = if total.is_some() || value.get("has_more").is_some() {
            "There are more"
        } else {
            "There may be more"
        };
        let instead = asked
            .iter()
            .find(|(known, _)| TURNS.contains(&&**known) && known != name)
            .map(|(known, _)| format!(" in place of --{}", known.replace('_', "-")))
            .unwrap_or_default();
        notes.push(format!(
            "{here}{of} here. {sure}: add --{} {next}{instead}, or --all.",
            name.replace('_', "-")
        ));
    }
    if operation.one_workspace && gave("workspace_id").is_none() {
        notes
            .push("This is the default workspace only: --workspace-id ID asks for another.".into());
    }
    notes
}

pub fn warnings(value: &Value) -> Vec<String> {
    let mut notes = Vec::new();
    for holder in [
        value,
        &value["data"],
        &value["meta"],
        &value["metadata"],
        &value["data"]["metadata"],
    ] {
        if holder["truncated"] == true {
            notes.push("OpenRouter cut this short, so any total here is partial.".into());
        }
        match &holder["warnings"] {
            Value::Array(all) => notes.extend(
                all.iter()
                    .map(|one| format!("OpenRouter warns: {}", plain(one))),
            ),
            Value::String(one) => notes.push(format!("OpenRouter warns: {one}")),
            _ => {}
        }
    }
    notes
}

pub const TURNS: [&str; 5] = ["offset", "cursor", "after", "after_id", "before_id"];

pub fn next(
    turns: Turn,
    value: &Value,
    asked: &[(String, String)],
    here: usize,
) -> Option<(&'static str, String)> {
    let number = |name: &str| {
        let (_, text) = asked.iter().find(|(known, _)| known == name)?;
        text.parse::<u64>().ok()
    };
    if value["has_more"] == false {
        return None;
    }
    if turns != Turn::Cursor && here == 0 && value["has_more"] != true {
        return None;
    }
    if turns == Turn::Offset {
        let here = here as u64;
        let next = number("offset").unwrap_or(0).checked_add(here)?;
        let more = match value["total_count"].as_u64() {
            Some(total) => next < total,
            // 50 is the smallest page OpenRouter gives by itself.
            None => value["has_more"] == true || here >= number("limit").unwrap_or(50),
        };
        return more.then(|| ("offset", next.to_string()));
    }
    if let Some(cursor) = ["next_cursor", "cursor"]
        .iter()
        .find_map(|from| value[*from].as_str().filter(|cursor| !cursor.is_empty()))
    {
        return Some(("cursor", cursor.to_owned()));
    }
    // Without a cursor of its own a list goes on from an id, by a name that its shape decides.
    let (name, from) = match value["_shape"] == "anthropic" {
        true if asked.iter().any(|(known, _)| known == "before_id") => ("before_id", "first_id"),
        true => ("after_id", "last_id"),
        false => ("after", "last_id"),
    };
    let id = value[from].as_str().filter(|_| value["has_more"] == true)?;
    Some((name, id.to_owned()))
}

pub fn plain(value: &Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned)
}
