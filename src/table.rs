use dekopon_provider_sdk::{Reuse, provider::Row};
use serde::{Deserialize, Deserializer, de};
use std::str::FromStr;
use std::sync::LazyLock;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Operation {
    pub command: String,
    pub also: Vec<String>,
    pub method: Method,
    pub path: String,
    access: Access,
    pub key: Key,
    pub marks: Vec<Mark>,
    #[serde(default)]
    pub about: String,
    pub note: String,
    pub args: Vec<Argument>,
    pub sends: Vec<Body>,
    pub turns: Option<Turn>,
    #[serde(default)]
    pub one_workspace: bool,
    pub answers: Vec<String>,
    pub form: Form,
    pub fields: Vec<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Access {
    Read,
    Write,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Key {
    Ordinary,
    Management,
    Either,
    Browser,
    None,
    Unknown,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Form {
    #[serde(rename = "")]
    Other,
    List,
    Data,
    Object,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Turn {
    Cursor,
    After,
    Offset,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "UPPERCASE")]
pub enum Method {
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

impl Method {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Patch => "PATCH",
            Self::Delete => "DELETE",
        }
    }
}

impl FromStr for Method {
    type Err = de::value::Error;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::deserialize(de::value::StrDeserializer::new(text))
    }
}

#[derive(Debug, PartialEq)]
pub enum Mark {
    Elsewhere,
    GetThatWrites,
    GivesSecret(String),
    GuideOnly,
    Money,
    OpenLink,
    People,
    Quote,
    Retired,
    TakesSecret(String),
    TestRequest,
    Text,
    Unreviewed,
}

impl<'de> Deserialize<'de> for Mark {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        let mark = String::deserialize(input)?;
        Ok(match mark.split_once('=').unwrap_or((&mark, "")) {
            ("takes-secret", field) if !field.is_empty() => Self::TakesSecret(field.into()),
            ("gives-secret", field) if !field.is_empty() => Self::GivesSecret(field.into()),
            _ => match mark.as_str() {
                "elsewhere" => Self::Elsewhere,
                "get-that-writes" => Self::GetThatWrites,
                "guide-only" => Self::GuideOnly,
                "money" => Self::Money,
                "open-link" => Self::OpenLink,
                "people" => Self::People,
                "quote" => Self::Quote,
                "retired" => Self::Retired,
                "test-request" => Self::TestRequest,
                "text" => Self::Text,
                "unreviewed" => Self::Unreviewed,
                _ => return Err(de::Error::custom(format!("unknown mark {mark:?}"))),
            },
        })
    }
}

impl Operation {
    pub fn writes(&self) -> bool {
        self.access == Access::Write || self.marks.contains(&Mark::Unreviewed)
    }

    pub fn takes_secrets(&self) -> impl Iterator<Item = &str> {
        self.marks.iter().filter_map(|mark| match mark {
            Mark::TakesSecret(field) => Some(field.as_str()),
            _ => None,
        })
    }

    pub fn gives_secrets(&self) -> impl Iterator<Item = &str> {
        self.marks.iter().filter_map(|mark| match mark {
            Mark::GivesSecret(field) => Some(field.as_str()),
            _ => None,
        })
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Body {
    #[serde(rename = "as")]
    pub kind: Sent,
    pub need: Vec<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Sent {
    Json,
    Multipart,
    Form,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Argument {
    pub name: String,
    #[serde(rename = "in")]
    pub place: Place,
    pub kind: Kind,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub choices: Vec<serde_json::Value>,
    #[serde(default)]
    pub shape: String,
    #[serde(default)]
    pub whole: String,
    #[serde(default)]
    pub null: bool,
    #[serde(default)]
    pub about: String,
    #[serde(default)]
    pub flag: String,
    pub only: Option<Sent>,
}

#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    Path,
    Query,
    Header,
    Body,
}

#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    String,
    Integer,
    Number,
    Boolean,
    Strings,
    Json,
    TextOrJson,
    File,
}

#[expect(
    clippy::expect_used,
    reason = "Rows requires infallible access to the embedded table checked in tests"
)]
pub static OPERATIONS: LazyLock<Vec<Operation>> = LazyLock::new(|| {
    include_str!("../api/operations.jsonl")
        .lines()
        .map(|line| serde_json::from_str(line).expect("operations.jsonl is checked by a test"))
        .collect()
});

static LABELS: LazyLock<Vec<(String, String)>> = LazyLock::new(|| {
    OPERATIONS
        .iter()
        .map(|operation| {
            let access = if operation.writes() { "write" } else { "read" };
            (
                operation.command.replace(' ', "."),
                format!("{access}: {} {}", operation.method.as_str(), operation.path),
            )
        })
        .collect()
});

pub static ROWS: LazyLock<Vec<Row>> = LazyLock::new(|| {
    LABELS
        .iter()
        .map(|(name, description)| Row {
            name,
            description,
            reuse: Reuse::default(),
        })
        .chain([Row {
            name: "unlisted",
            description: "write: any path OpenRouter has and this version doesn't list",
            reuse: Reuse::default(),
        }])
        .collect()
});

pub fn find(method: Method, path: &str) -> Option<usize> {
    // As in api/search.py, a more specific route owns the path even for an unlisted method.
    OPERATIONS
        .iter()
        .enumerate()
        .filter_map(|(index, operation)| {
            let mut parts = path.split('/');
            let mut holes = 0;
            for segment in operation.path.split('/') {
                let part = parts.next()?;
                if segment.starts_with('{') && !part.is_empty() {
                    holes += 1;
                } else if segment != part {
                    return None;
                }
            }
            parts
                .next()
                .is_none()
                .then_some((holes, operation.method != method, index))
        })
        .min()
        .and_then(|(_, wrong_method, index)| (!wrong_method).then_some(index))
}
