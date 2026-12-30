use crate::show::{Answer, plain};
use crate::table::{Mark, Operation};
use dekopon_provider_sdk::provider::{Code, Failure, Header, HttpError, HttpErrorCode};
use serde_json::Value;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Why {
    Words,
    NoLogin,
    BadLogin,
    Right,
    Plan,
    Budget,
    Blocked,
    NoCredit,
    Payment,
    Busy,
    Missing,
    Gone,
    Elsewhere,
    Refused,
    Broke,
    MayHaveHappened,
    Unanswered,
}

#[derive(Debug)]
pub struct Failed {
    pub why: Why,
    text: String,
}

impl From<&str> for Failed {
    fn from(text: &str) -> Self {
        Self::words(text)
    }
}

impl From<String> for Failed {
    fn from(text: String) -> Self {
        Self::words(text)
    }
}

impl From<std::io::Error> for Failed {
    fn from(error: std::io::Error) -> Self {
        Self::answer(&format!("Could not transfer the reply: {error}"))
    }
}

impl From<dekopon_provider_sdk::asset::AssetError> for Failed {
    fn from(error: dekopon_provider_sdk::asset::AssetError) -> Self {
        Self::answer(&format!("Could not transfer the reply: {error}"))
    }
}

impl Failed {
    pub fn answer(text: &str) -> Self {
        Self {
            why: Why::Broke,
            text: text.to_owned(),
        }
    }

    pub fn words(text: impl Into<String>) -> Self {
        Self {
            why: Why::Words,
            text: text.into(),
        }
    }

    pub fn has_an_answer(&self) -> bool {
        matches!(self.why, Why::Broke | Why::Payment)
    }

    pub fn unanswered(error: &HttpError, writes: bool) -> Self {
        let sent = matches!(
            error.code,
            HttpErrorCode::Timeout
                | HttpErrorCode::Protocol
                | HttpErrorCode::ResponseTooLarge
                | HttpErrorCode::Internal
        );
        let (why, next) = match (sent, writes) {
            (true, true) => (
                Why::MayHaveHappened,
                "It may have taken effect: look before sending it again.",
            ),
            (true, false) if error.code == HttpErrorCode::ResponseTooLarge => (
                Why::Unanswered,
                "The answer is over this chat's limit: ask for less.",
            ),
            (true, false) => (Why::Unanswered, "Nothing was changed."),
            (false, _) => (Why::Unanswered, "It never reached OpenRouter."),
        };
        Self {
            why,
            text: format!("{error}. {next}"),
        }
    }
}

impl fmt::Display for Failed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

impl Failure for Failed {
    fn code(&self) -> Code {
        match self.why {
            Why::Words => Code::INVALID_INPUT,
            Why::NoLogin => Code::new("no-login"),
            Why::BadLogin => Code::new("bad-login"),
            Why::Right => Code::new("not-allowed"),
            Why::Plan => Code::new("needs-a-plan"),
            Why::Budget => Code::new("over-a-limit"),
            Why::Blocked => Code::new("blocked"),
            Why::NoCredit => Code::new("no-credit"),
            Why::Payment => Code::new("payment-asked"),
            Why::Busy => Code::new("busy").exiting(75),
            Why::Missing => Code::new("not-found"),
            Why::Gone => Code::new("retired"),
            Why::Elsewhere => Code::new("elsewhere"),
            Why::Refused => Code::new("refused"),
            Why::Broke => Code::new("answer-has-an-error"),
            Why::MayHaveHappened => Code::new("may-have-happened").exiting(5),
            Why::Unanswered => Code::new("unanswered"),
        }
    }
}

pub fn judge(
    operation: Option<&Operation>,
    writes: bool,
    status: u16,
    headers: &[Header],
    answer: &Answer,
    now_ms: u64,
) -> Option<Failed> {
    let empty = Value::Null;
    let value = match answer {
        Answer::Json(value) => value,
        _ => &empty,
    };
    if (200..300).contains(&status) {
        return service_error(value, writes);
    }

    let header = |name: &str| {
        let found = headers
            .iter()
            .find(|header| header.name.eq_ignore_ascii_case(name))?;
        std::str::from_utf8(&found.value).ok()
    };
    let error = if value["error"].is_null() {
        value
    } else {
        &value["error"]
    };
    let about = &error["metadata"];
    let words = match answer {
        Answer::Text { text, .. } => text.chars().take(300).collect(),
        _ => said(error),
    };
    let low = words.to_lowercase();
    let says = |any: &[&str]| any.iter().any(|one| low.contains(one));
    let kind = [
        &about["error_type"],
        &error["error_type"],
        &value["error_type"],
        &error["type"],
    ]
    .into_iter()
    .find_map(Value::as_str)
    .unwrap_or_default();
    let limit = about["limit_source"].as_str().unwrap_or_default();
    let wait = header("retry-after")
        .and_then(|text| text.parse::<u64>().ok())
        .or_else(|| {
            let reset: u64 = header("x-ratelimit-reset")?.parse().ok()?;
            Some(reset.checked_sub(now_ms)?.div_ceil(1000))
        });

    let (why, mut next) = match status {
        300..=399 => (Why::Elsewhere, match header("location") {
            Some(address) if address.contains("[redacted]") || operation.is_some_and(|op| op.marks.contains(&Mark::Elsewhere)) => format!("What you asked for is at {address}. Dekopon took the signature out of that address, so it can't be opened from here."),
            Some(address) => format!("What you asked for is at {address}, where this command can't follow."),
            None => "It sent this on to another address, where this command can't follow.".into(),
        }),
        401 if says(&["no api key", "missing authentication", "no cookie auth", "malformed"]) => {
            (Why::NoLogin, "No login reached OpenRouter: this chat's settings give this command none, or a broken one.".into())
        }
        401 => (Why::BadLogin, "The login is wrong, expired or deleted. Whoever owns it must replace it.".into()),
        402 if limit == "openrouter_in_flight_budget" => (Why::Busy, "Other requests hold the credit that's left.".into()),
        402 if operation.is_some_and(|operation| operation.marks.contains(&Mark::Quote)) => {
            (Why::Payment, "That is the price, printed above. Paying it takes a wallet, which Dekopon doesn't have, so nothing was bought.".into())
        }
        402 => (Why::NoCredit, "The account is out of credit: openrouter credits shows what's left.".into()),
        403 if !limit.is_empty() => (Why::Budget, match about["resets_at"].as_str() {
            Some(at) => format!("A spending limit stopped this. It starts over at {at}."),
            None => "A spending limit stopped this, and it doesn't start over by itself.".into(),
        }),
        403 if !about["patterns"].is_null() || ["content_policy_violation", "refusal"].contains(&kind) => {
            (Why::Blocked, "A guardrail or the model's provider refused what the request says.".into())
        }
        403 if kind == "permission_denied" || says(&["permission", "management key"]) => {
            (Why::Right, "This chat's login may not do that.".into())
        }
        403 if says(&["enterprise", " plan", "beta"]) => (Why::Plan, "The account's plan doesn't include this.".into()),
        404 => (Why::Missing, "There's no such thing here: a wrong id, another workspace, or a feature this account doesn't have.".into()),
        410 => (Why::Gone, "OpenRouter has retired this.".into()),
        429 | 503 => (Why::Busy, String::new()),
        408 | 500.. if writes => (Why::MayHaveHappened, "It may have taken effect: look before sending it again.".into()),
        500.. => (Why::Refused, "That's a fault on their side; try again later.".into()),
        _ => (Why::Refused, String::new()),
    };
    if why == Why::Busy {
        next += &match wait {
            _ if header("x-should-retry") == Some("false") => {
                " OpenRouter says not to repeat it as it is.".to_owned()
            }
            Some(seconds) => format!(" Wait {seconds} seconds."),
            None => " Wait before trying again.".to_owned(),
        };
    }
    if let Some(hint) = about["remedy_hint"].as_str() {
        next += &format!(" {hint}");
    }
    Some(Failed {
        why,
        text: format!(
            "OpenRouter said {status}: {}. {}",
            words.trim_end_matches('.'),
            next.trim()
        )
        .trim_end()
        .to_owned(),
    })
}

pub fn service_error(value: &Value, writes: bool) -> Option<Failed> {
    let error = broke(value, writes)?;
    Some(event_error(error, writes))
}

pub fn event_error(error: &Value, writes: bool) -> Failed {
    Failed::answer(&format!(
        "OpenRouter answered, then said: {}.{}",
        said(error),
        if writes {
            " The request may have been charged. Check before repeating it."
        } else {
            ""
        }
    ))
}

fn broke(value: &Value, writes: bool) -> Option<&Value> {
    let kind = value["type"].as_str().unwrap_or_default();
    if kind == "error" || kind == "response.failed" {
        return Some(
            value
                .get("error")
                .filter(|error| !error.is_null())
                .or_else(|| {
                    value["response"]
                        .get("error")
                        .filter(|error| !error.is_null())
                })
                .unwrap_or(value),
        );
    }
    if !value["error"].is_null() && (writes || value["status"].is_null()) {
        return Some(&value["error"]);
    }
    value["choices"].as_array()?.iter().find_map(|choice| {
        (!choice["error"].is_null())
            .then_some(&choice["error"])
            .or_else(|| (choice["finish_reason"] == "error").then_some(choice))
    })
}

fn said(error: &Value) -> String {
    [&error["message"], &error["detail"], &error["title"], error]
        .into_iter()
        .find_map(Value::as_str)
        .map_or_else(
            || {
                if error.is_null() {
                    "no reason given".to_owned()
                } else {
                    plain(error).chars().take(300).collect()
                }
            },
            |text| text.trim_end_matches('.').to_owned(),
        )
}
