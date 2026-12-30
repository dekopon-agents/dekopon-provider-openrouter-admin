use crate::table::{Operation, Turn};
use serde_json::{Value, json};
use std::io::{self, Write};

pub enum Answer {
    Json(Value),
    Text { media: String, text: String },
    Bytes(Vec<u8>),
}

impl Answer {
    pub fn read(media: &str, bytes: Vec<u8>) -> Self {
        let media = crate::files::essence(media);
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
                Err(error) => Self::Bytes(error.into_bytes()),
            };
        }
        Self::Bytes(bytes)
    }

    pub fn print(&self, one_line: bool, out: &mut impl Write) -> io::Result<()> {
        let mut out = io::BufWriter::with_capacity(crate::files::PIECE, out);
        match self {
            Self::Json(value) if one_line => writeln!(out, "{value}")?,
            Self::Json(value) => writeln!(out, "{value:#}")?,
            Self::Text { media, text } if one_line => {
                let said = json!({"content_type": media, "text": text});
                writeln!(out, "{said}")?;
            }
            Self::Text { text, .. } => out.write_all(text.as_bytes())?,
            Self::Bytes(bytes) => out.write_all(bytes)?,
        }
        out.flush()
    }
}

pub fn notes(
    operation: &Operation,
    value: &Value,
    asked: &[(String, String)],
    page_size: Option<usize>,
    saving: bool,
) -> Vec<String> {
    let mut notes = Vec::new();
    let gave = |name: &str| {
        asked
            .iter()
            .find(|(known, _)| known == name)
            .map(|(_, text)| &**text)
    };
    if let Some(here) = page_size
        && let Some(turns) = operation.turns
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
        let all = if saving { "" } else { ", or --all" };
        notes.push(format!(
            "{here}{of} here. {sure}: add --{} {next}{instead}{all}.",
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

pub fn saved_notes(
    operation: Option<&Operation>,
    body: &dekopon_provider_sdk::asset::Handle,
    query: &[(String, String)],
) -> Result<(), crate::Failed> {
    use serde::de::{Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};
    use std::fmt;

    // A saved list needs a count for pagination, but none of its rows for display.
    struct Summary {
        fields: Value,
        count: Option<usize>,
    }

    // A choice can carry a large generated message even when another choice failed.
    #[derive(serde::Deserialize)]
    struct Choice {
        #[serde(default)]
        error: Value,
        #[serde(default)]
        finish_reason: Value,
    }

    impl<'de> Visitor<'de> for Summary {
        type Value = Self;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("an OpenRouter response")
        }

        fn visit_unit<E>(self) -> Result<Self, E> {
            Ok(self)
        }
        fn visit_str<E>(self, _: &str) -> Result<Self, E> {
            Ok(self)
        }
        fn visit_bool<E>(self, _: bool) -> Result<Self, E> {
            Ok(self)
        }
        fn visit_u64<E>(self, _: u64) -> Result<Self, E> {
            Ok(self)
        }
        fn visit_i64<E>(self, _: i64) -> Result<Self, E> {
            Ok(self)
        }
        fn visit_f64<E>(self, _: f64) -> Result<Self, E> {
            Ok(self)
        }

        fn visit_seq<A: SeqAccess<'de>>(mut self, mut rows: A) -> Result<Self, A::Error> {
            let mut count = 0;
            while rows.next_element::<IgnoredAny>()?.is_some() {
                count += 1;
            }
            self.count = Some(count);
            Ok(self)
        }

        fn visit_map<A: MapAccess<'de>>(mut self, mut map: A) -> Result<Self, A::Error> {
            while let Some(key) = map.next_key::<String>()? {
                match key.as_str() {
                    "data" | "metadata" | "meta" | "response" => {
                        let inner = map.next_value::<Summary>()?;
                        if key == "data" {
                            self.count = inner.count;
                        }
                        self.fields[key] = inner.fields;
                    }
                    "choices" => {
                        let choices = map.next_value::<Option<Vec<Choice>>>()?;
                        if let Some(choices) = choices {
                            self.fields[key] =
                                Value::Array(choices.into_iter().map(|one| json!({"error":one.error,"finish_reason":one.finish_reason})).collect());
                        }
                    }
                    "error" | "type" | "status" | "message" | "detail" | "title" | "warnings"
                    | "truncated" | "total_count" | "has_more" | "next_cursor" | "cursor"
                    | "_shape" | "first_id" | "last_id" => self.fields[key] = map.next_value()?,
                    _ => {
                        map.next_value::<IgnoredAny>()?;
                    }
                }
            }
            Ok(self)
        }
    }

    impl<'de> serde::Deserialize<'de> for Summary {
        fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
            de.deserialize_any(Summary {
                fields: Value::Null,
                count: None,
            })
        }
    }

    let input = crate::files::Reader::new(body);
    let summary = serde_json::from_reader::<_, Summary>(io::BufReader::with_capacity(
        crate::files::PIECE,
        input,
    ));
    let summary = match summary {
        Ok(summary) => summary,
        Err(error) if error.is_io() => return Err(crate::Failed::answer(&error.to_string())),
        // File contents can be arbitrary bytes even with a JSON media type.
        Err(_) => return Ok(()),
    };
    if let Some(op) = operation {
        for note in notes(op, &summary.fields, query, summary.count, true)
            .into_iter()
            .chain(warnings(&summary.fields))
        {
            crate::tell(&note);
        }
    }
    if let Some(error) =
        crate::fail::service_error(&summary.fields, operation.is_none_or(Operation::writes))
    {
        return Err(error);
    }
    Ok(())
}
