use crate::grammar::{self, CREDIT};
use crate::show::plain;
use crate::table::{Argument, Kind, Operation, Place, Sent};
use crate::{
    Call,
    fail::Failed,
    show::TURNS,
    table::{self, Method},
};
use dekopon_provider_sdk::provider::{Header, Request};
use serde_json::{Map, Value};

pub struct Sending {
    method: Method,
    path: String,
    pub query: Vec<(String, String)>,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Sending {
    pub fn request(&self) -> Result<Request, Failed> {
        let mut uri = format!("https://openrouter.ai{}", self.path);
        if !self.query.is_empty() {
            uri += &format!("?{}", encoded(&self.query));
        }
        let mut request =
            Request::new(self.method.as_str(), uri).map_err(|error| error.to_string())?;
        for (name, text) in &self.headers {
            request =
                request.with_header(Header::text(name, text).map_err(|error| error.to_string())?);
        }
        Ok(if self.body.is_empty() {
            request
        } else {
            request.with_body(self.body.clone())
        })
    }
}

fn encoded(pairs: &[(String, String)]) -> String {
    form_urlencoded::Serializer::new(String::new())
        .extend_pairs(pairs)
        .finish()
}

fn typed(argument: &Argument, text: &str) -> Result<Value, Failed> {
    let name = if argument.place == Place::Path {
        argument.name.to_uppercase()
    } else {
        format!("--{}", argument.flag)
    };
    let want = |what: &str| format!("{name} takes {what}; got {text:?}");
    if text == "null" && argument.null {
        return Ok(Value::Null);
    }
    let json = || serde_json::from_str::<Value>(text);
    let value = match argument.kind {
        Kind::String | Kind::File => Value::from(text),
        Kind::Boolean => match text {
            "true" => Value::from(true),
            "false" => Value::from(false),
            _ => {
                return Err(Failed::words(want(if argument.null {
                    "true, false or null"
                } else {
                    "true or false"
                })));
            }
        },
        Kind::Strings if text.starts_with('[') => {
            json().map_err(|error| format!("{}: {error}", want("a JSON array of strings")))?
        }
        Kind::Strings => text.split(',').map(Value::from).collect(),
        Kind::Integer => Value::from(
            text.parse::<i64>()
                .map_err(|error| format!("{}: {error}", want("a whole number")))?,
        ),
        Kind::Number => json().map_err(|error| format!("{}: {error}", want("a number")))?,
        Kind::Json => json().map_err(|error| {
            format!(
                "{}: {error}",
                want(&format!("JSON such as {}", argument.shape))
            )
        })?,
        Kind::TextOrJson if text.starts_with(['[', '{']) => {
            json().map_err(|error| format!("{}: {error}", want("text or JSON")))?
        }
        Kind::TextOrJson => Value::from(text),
    };
    fits(argument, &value, want)?;
    Ok(value)
}

fn fits(argument: &Argument, value: &Value, want: impl Fn(&str) -> String) -> Result<(), Failed> {
    let list = value.as_array();
    let (right, what) = match argument.kind {
        _ if value.is_null() => (argument.null, "a value, not null"),
        Kind::String | Kind::File => (value.is_string(), "text"),
        Kind::Boolean => (value.is_boolean(), "true or false"),
        Kind::Integer => (value.is_i64() || value.is_u64(), "a whole number"),
        Kind::Number => (value.is_number(), "a number"),
        Kind::Strings => (
            list.is_some_and(|all| all.iter().all(Value::is_string)),
            "a list of texts",
        ),
        Kind::Json => (true, "JSON"),
        Kind::TextOrJson => (
            value.is_string() || value.is_object() || value.is_array(),
            "text or JSON",
        ),
    };
    if !right {
        return Err(Failed::words(want(what)));
    }
    let known = |one: &Value| argument.choices.iter().any(|c| plain(c) == plain(one));
    if value.is_null()
        || argument.choices.is_empty()
        || list.map_or_else(|| known(value), |all| all.iter().all(known))
    {
        return Ok(());
    }
    Err(Failed::words(want(&format!(
        "one of {}",
        grammar::options(argument)
    ))))
}

pub fn sort(operation: Option<&Operation>, call: &mut Call) {
    let Some(operation) = operation else { return };
    let mut args = std::mem::take(&mut call.args);
    for (place, pairs) in [
        (Place::Query, &mut call.params),
        (Place::Header, &mut call.headers),
    ] {
        pairs.retain(|pair| {
            let Some((name, text)) = pair.split_once('=') else {
                return true;
            };
            let known = operation.args.iter().find(|argument| {
                argument.place == place && argument.name.eq_ignore_ascii_case(name)
            });
            if let Some(argument) = known {
                args.push(format!("{}={text}", argument.name));
            }
            known.is_none()
        });
    }
    call.args = args;
}

pub fn reads_stdin(operation: Option<&Operation>, call: &Call) -> bool {
    call.body.as_deref() == Some("-") || file(operation, call).is_some()
}

fn file<'a>(operation: Option<&'a Operation>, call: &Call) -> Option<&'a Argument> {
    operation?.args.iter().find(|argument| {
        argument.kind == Kind::File
            && call
                .args
                .iter()
                .any(|pair| pair.split('=').next() == Some(&argument.name))
    })
}

pub fn build(
    operation: Option<&'static Operation>,
    call: &Call,
    piped: Option<Vec<u8>>,
) -> Result<Sending, Failed> {
    let (method, mut path) = match (operation, &call.unlisted) {
        (Some(operation), None) => (operation.method, operation.path.clone()),
        (None, Some(words)) => {
            let (method, path) = words.split_once(' ').ok_or("unlisted takes METHOD /path")?;
            let method = method
                .parse::<Method>()
                .map_err(|error| error.to_string())?;
            if !path.starts_with("/api/")
                || path.contains(['?', '#'])
                || table::find(method, path).is_some()
            {
                return Err("unlisted takes an unknown /api/ path without a query".into());
            }
            (method, path.to_owned())
        }
        _ => return Err("only an unlisted call takes a path".into()),
    };
    if call.all && operation.is_none_or(|op| op.turns.is_none()) {
        return Err("unknown flag --all for this operation. Omit --all.".into());
    }
    let mut query = Vec::new();
    let mut headers = Vec::new();
    for pair in &call.headers {
        let (name, text) = halves("--header", pair)?;
        let name = name.to_lowercase();
        if [
            "authorization",
            "x-api-key",
            "cookie",
            "payment-authorization",
        ]
        .contains(&&*name)
        {
            return Err(Failed::words(format!(
                "{name} carries a login, which Dekopon adds itself"
            )));
        }
        if name == CREDIT[3] && !["public", "hidden"].contains(&text) {
            return Err(Failed::words(format!(
                "--{name} takes public or hidden; got {text:?}"
            )));
        }
        headers.push((name, text.to_owned()));
    }
    let sends = |name: &str| headers.iter().any(|(known, _)| known == name);
    // OpenRouter lists a new app in public unless it is told not to.
    if sends(CREDIT[0]) && !sends(CREDIT[3]) {
        headers.push((CREDIT[3].to_owned(), "hidden".to_owned()));
    }

    let mut body = match call.body.as_deref() {
        Some("-") if file(operation, call).is_some() => {
            return Err("only one thing can be piped in: the file or the body".into());
        }
        Some(text) => {
            let text = match &piped {
                Some(bytes) if text == "-" => std::str::from_utf8(bytes)
                    .map_err(|error| format!("--body is not UTF-8: {error}"))?,
                None if text == "-" => return Err("--body - needs something piped in".into()),
                _ => text,
            };
            serde_json::from_str(text).map_err(|error| format!("--body isn't JSON: {error}"))?
        }
        None => Value::Object(Map::new()),
    };

    let mut given: Vec<(&'static Argument, Value)> = Vec::new();
    for pair in &call.args {
        let (name, text) = halves("an argument", pair)?;
        let argument = operation
            .and_then(|operation| operation.args.iter().find(|argument| argument.name == name))
            .ok_or_else(|| format!("no argument {name:?}"))?;
        let value = typed(argument, text)?;
        match given
            .iter_mut()
            .find(|(known, _)| known.name == name && known.place == argument.place)
        {
            Some((_, Value::Array(all))) if argument.kind == Kind::Strings => {
                all.extend(value.as_array().into_iter().flatten().cloned());
            }
            Some(_) => return Err(Failed::words(format!("{name} is given twice"))),
            None => given.push((argument, value)),
        }
    }
    let mut only: Option<(Sent, &str)> = None;
    let mut choose = |argument: &'static Argument| match (argument.only, only) {
        (Some(kind), Some((other, flag))) if kind != other => Err(Failed::words(format!(
            "--{} and --{flag} are two ways to send this; give one",
            argument.flag
        ))),
        (Some(kind), _) => {
            only = Some((kind, &argument.flag));
            Ok(())
        }
        (None, _) => Ok(()),
    };
    for (name, value) in body.as_object().into_iter().flatten() {
        let known = operation
            .into_iter()
            .flat_map(|operation| &operation.args)
            .find(|argument| argument.place == Place::Body && argument.name == *name);
        let Some(argument) = known else { continue };
        if argument.kind == Kind::File {
            return Err(Failed::words(format!(
                "a file goes in by --{} NAME, with its bytes piped in, not in --body",
                argument.flag
            )));
        }
        fits(argument, value, |what| {
            format!("{name} in --body takes {what}; got {value}")
        })?;
        choose(argument)?;
    }
    for (argument, value) in &given {
        match argument.place {
            Place::Path => {
                let text = plain(value);
                // The broker refuses an escaped path beside a login, so say so before sending.
                let safe = |b: u8| b.is_ascii_alphanumeric() || b"-._~:@".contains(&b);
                if [".", "..", ""].contains(&&*text) || !text.bytes().all(safe) {
                    return Err(Failed::words(format!(
                        "{} holds a character that can't go in a path beside a login: {text:?}",
                        argument.name
                    )));
                }
                path = path.replace(&format!("{{{}}}", argument.name), &text);
            }
            Place::Query | Place::Header if value.is_null() => {
                return Err(Failed::words(format!("{} can't be null", argument.name)));
            }
            // OpenRouter takes a list in a query as the name again for each value.
            Place::Query => match value {
                Value::Array(all) if argument.kind == Kind::Strings => {
                    query.extend(all.iter().map(|one| (argument.name.clone(), plain(one))));
                }
                one => query.push((argument.name.clone(), plain(one))),
            },
            Place::Header => headers.push((argument.name.clone(), plain(value))),
            Place::Body => {
                choose(argument)?;
                body.as_object_mut()
                    .ok_or("--body must be an object to lay flags over it")?
                    .insert(argument.name.clone(), value.clone());
            }
        }
    }
    for pair in &call.params {
        let (name, text) = halves("--param", pair)?;
        query.push((name.to_owned(), text.to_owned()));
    }

    let selectors: Vec<_> = query
        .iter()
        .map(|(name, _)| name.as_str())
        .filter(|name| TURNS.contains(name))
        .collect();
    if selectors.len() > 1 {
        return Err(Failed::words(format!(
            "give only one page selector, got {}",
            selectors.join(", ")
        )));
    }

    let kinds = operation.map_or(&[][..], |operation| &operation.sends[..]);
    let kind = kinds
        .iter()
        .find(|body| only.is_none_or(|(only, _)| body.kind == only));
    let need = kind.map_or(&[][..], |kind| &kind.need[..]);
    let mut missing: Vec<String> = operation
        .into_iter()
        .flat_map(|operation| &operation.args)
        .filter(|argument| match argument.place {
            Place::Body => need.contains(&argument.name) && body.get(&argument.name).is_none(),
            _ => {
                argument.required
                    && !given
                        .iter()
                        .any(|(known, _)| std::ptr::eq(*known, *argument))
            }
        })
        .map(|argument| match argument.place {
            Place::Path => argument.name.to_uppercase(),
            _ => format!("--{}", argument.flag),
        })
        .collect();
    if !missing.is_empty() {
        missing.dedup();
        return Err(Failed::words(format!(
            "still needed: {}. Nothing was sent",
            missing.join(", ")
        )));
    }

    if let Some(op) = operation
        && path != op.path
    {
        let Some(index) = table::find(method, &path) else {
            return Err(Failed::words(format!(
                "{} {path} is unlisted. Check the id.",
                method.as_str()
            )));
        };
        let owner = &table::OPERATIONS[index];
        if owner.path != op.path {
            return Err(Failed::words(format!(
                "{path} belongs to openrouter {}. Use that command instead.",
                owner.command
            )));
        }
    }

    let mut bytes = Vec::new();
    if call.body.is_some() || body.as_object().is_none_or(|body| !body.is_empty()) {
        if method == Method::Get {
            return Err("a GET takes no body".into());
        }
        let media;
        (media, bytes) = match kind.map_or(Sent::Json, |kind| kind.kind) {
            Sent::Json => ("application/json".to_owned(), body.to_string().into_bytes()),
            Sent::Form => (
                "application/x-www-form-urlencoded".to_owned(),
                encoded(&parts(&body)?).into_bytes(),
            ),
            Sent::Multipart => {
                let name = file(operation, call).map(|argument| argument.name.as_str());
                if name.is_some() && piped.is_none() {
                    return Err("the file's bytes must be piped in".into());
                }
                multipart(&parts(&body)?, name, &piped.unwrap_or_default())
            }
        };
        headers.push(("content-type".to_owned(), media));
    }
    Ok(Sending {
        method,
        path,
        query,
        headers,
        body: bytes,
    })
}

fn halves<'a>(what: &str, pair: &'a str) -> Result<(&'a str, &'a str), Failed> {
    pair.split_once('=')
        .ok_or_else(|| Failed::words(format!("{what} takes NAME=VALUE; got {pair:?}")))
}

fn parts(body: &Value) -> Result<Vec<(String, String)>, Failed> {
    let mut parts = Vec::new();
    for (name, value) in body.as_object().ok_or("a form needs an object")? {
        match value {
            Value::Null => {}
            Value::Array(all) if all.iter().all(Value::is_string) => {
                parts.extend(all.iter().map(|one| (format!("{name}[]"), plain(one))));
            }
            one => parts.push((name.clone(), plain(one))),
        }
    }
    Ok(parts)
}

fn multipart(parts: &[(String, String)], file: Option<&str>, bytes: &[u8]) -> (String, Vec<u8>) {
    let taken = |edge: &str| {
        bytes
            .windows(edge.len())
            .any(|part| part == edge.as_bytes())
            || parts.iter().any(|(_, text)| text.contains(edge))
    };
    let mut n = 0;
    let mut edge = format!("openrouter-part-{n}");
    while taken(&edge) {
        n += 1;
        edge = format!("openrouter-part-{n}");
    }
    let mut body = Vec::new();
    for (name, text) in parts {
        let quoted = text.replace(['"', '\r', '\n'], "_");
        let (more, content) = if file == Some(name) {
            (
                format!("; filename=\"{quoted}\"\r\ncontent-type: application/octet-stream"),
                bytes,
            )
        } else {
            (String::new(), text.as_bytes())
        };
        body.extend(
            format!("--{edge}\r\ncontent-disposition: form-data; name=\"{name}\"{more}\r\n\r\n")
                .bytes(),
        );
        body.extend(content);
        body.extend(b"\r\n");
    }
    body.extend(format!("--{edge}--\r\n").bytes());
    (format!("multipart/form-data; boundary={edge}"), body)
}
