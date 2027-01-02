mod events;
mod fail;
mod files;
mod grammar;
mod send;
mod show;
mod spend;
pub mod table;

use clap::{ArgMatches, Command, CommandFactory, FromArgMatches, error::ErrorKind};
use dekopon_provider_sdk::provider::{
    Assets, Clock, Http, Proposal, Provider, Row, Rows, Stdout, StreamedResponse, Table, Usage,
    stdin,
};
use fail::Failed;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use show::Answer;
use std::io::{Read, Write};
use table::{Method, OPERATIONS, Operation, Place, ROWS};

dekopon_provider_sdk::skills!("openrouter-admin/SKILL.md");

pub struct OpenRouter;
pub struct Operations;

const PAGES: usize = 20;

#[derive(Debug, Default, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Call {
    /// The path of a call the table doesn't know, as METHOD /path
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unlisted: Option<String>,
    /// NAME=VALUE for each argument, by OpenRouter's own names
    #[serde(default)]
    pub args: Vec<String>,
    /// NAME=VALUE for each query value the table doesn't know
    #[serde(default)]
    pub params: Vec<String>,
    /// NAME=VALUE for each header the table doesn't know
    #[serde(default)]
    pub headers: Vec<String>,
    /// The body as JSON, or - for stdin
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// One JSON value on one line, whatever the answer is
    #[serde(default)]
    pub json: bool,
    /// Attach this reply to the chat
    #[serde(default)]
    pub save: bool,
    /// Name for a multipart upload
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    /// Every page
    #[serde(default)]
    pub all: bool,
}

pub struct Words(Result<(&'static Row, Call), Failed>);

impl clap::Parser for Words {}
impl CommandFactory for Words {
    fn command() -> Command {
        grammar::command()
    }
    fn command_for_update() -> Command {
        grammar::command()
    }
}
impl FromArgMatches for Words {
    fn from_arg_matches(matches: &ArgMatches) -> Result<Self, clap::Error> {
        match shape(matches) {
            // As a help page: clap prints an error's own text after "error:" and before the usage.
            Some(Ok(whole)) => Command::new("shape")
                .override_help(whole + "\n")
                .try_get_matches_from(["shape", "--help"])
                .and_then(|_| Err(clap::Error::new(ErrorKind::DisplayHelp))),
            Some(Err(error)) => Ok(Self(Err(error))),
            None => Ok(Self(read(matches))),
        }
    }
    fn update_from_arg_matches(&mut self, matches: &ArgMatches) -> Result<(), clap::Error> {
        self.0 = read(matches);
        Ok(())
    }
}

fn shape(matches: &ArgMatches) -> Option<Result<String, Failed>> {
    let (index, at) = grammar::chosen(matches);
    let flag = at.ids().find(|id| *id == "+shape")?;
    let flag = at.get_one::<String>(flag.as_str())?;
    let args = &OPERATIONS[index?].args;
    let known = args
        .iter()
        .find(|argument| argument.flag == flag.trim_start_matches('-'));
    Some(match known {
        Some(argument) if !argument.whole.is_empty() => Ok(argument.whole.clone()),
        Some(argument) if !argument.shape.is_empty() => Ok(argument.shape.clone()),
        Some(argument) => Ok(grammar::every(argument)),
        None => Err(Failed::words(format!("there's no flag --{flag} here"))),
    })
}

fn read(matches: &ArgMatches) -> Result<(&'static Row, Call), Failed> {
    let (index, at) = grammar::chosen(matches);
    let many = |id: &str| -> Vec<String> {
        at.get_many::<String>(id)
            .into_iter()
            .flatten()
            .cloned()
            .collect()
    };
    let one = |id: &str| at.get_one::<String>(id);
    let mut call = Call {
        params: many("+param"),
        headers: many("+header"),
        body: one("+body").cloned(),
        json: at.get_flag("+json"),
        save: at.get_flag("+save"),
        file_name: at
            .ids()
            .find(|id| *id == "+file-name")
            .and_then(|id| one(id.as_str()))
            .cloned(),
        all: at.ids().any(|id| id == "+all") && at.get_flag("+all"),
        ..Call::default()
    };
    call.headers.extend(
        grammar::CREDIT
            .iter()
            .filter_map(|name| Some(format!("{name}={}", one(name)?))),
    );
    let index = if let Some(index) = index {
        from_flags(&OPERATIONS[index], at, &mut call);
        index
    } else {
        let method = at
            .get_one::<Method>("method")
            .ok_or("api takes a method and a path")?;
        let path = one("path").ok_or("api takes a method and a path")?;
        let index = by_hand(*method, path, &mut call)?;
        if let Some(name) = one("+file") {
            let Some(file) = OPERATIONS
                .get(index)
                .and_then(|op| op.args.iter().find(|arg| arg.kind == table::Kind::File))
            else {
                return Err("this path takes no --file".into());
            };
            call.args.push(format!("{}={name}", file.name));
        }
        index
    };
    let operation = OPERATIONS.get(index);
    send::sort(operation, &mut call);
    if !send::reads_stdin(operation, &call) {
        // The same check runs again with the request; here it answers before anyone is asked.
        send::build(operation, &call, send::Input::Check)?;
    }
    Ok((&ROWS[index], call))
}

fn from_flags(operation: &'static Operation, at: &ArgMatches, call: &mut Call) {
    let typed = |name: &str| at.get_many::<String>(name).into_iter().flatten();
    let paths = operation
        .args
        .iter()
        .filter(|argument| argument.place == Place::Path);
    let mut places: Vec<&str> = paths
        .clone()
        .flat_map(|argument| typed(&argument.name))
        .map(String::as_str)
        .collect();
    // A model is written AUTHOR/SLUG everywhere else, so take it that way too.
    if places.len() + 1 == paths.clone().count()
        && let Some(author) = paths.clone().position(|argument| argument.name == "author")
        && let Some((name, slug)) = places.get(author).and_then(|text| text.split_once('/'))
    {
        places.splice(author..=author, [name, slug]);
    }
    let mut give = |name: &str, text: &str| call.args.push(format!("{name}={text}"));
    for (argument, text) in paths.zip(places) {
        give(&argument.name, text);
    }
    for argument in operation
        .args
        .iter()
        .filter(|argument| argument.place != Place::Path)
    {
        typed(&argument.name).for_each(|text| give(&argument.name, text));
    }
    if let Some(argument) = grammar::in_place(operation)
        && let Some(text) = at.get_one::<String>("+in-place")
    {
        give(&argument.name, text);
    }
}

fn by_hand(method: Method, path: &str, call: &mut Call) -> Result<usize, Failed> {
    let (path, query) = path.split_once('?').unwrap_or((path, ""));
    if !path.starts_with("/api/") {
        return Err(Failed::words(format!(
            "a path starts with /api/, as in /api/v1/keys; got {path:?}"
        )));
    }
    for (name, value) in form_urlencoded::parse(query.as_bytes()) {
        if name.contains('=') {
            return Err(Failed::words(format!(
                "a query name cannot contain '=': {name:?}"
            )));
        }
        call.params.push(format!("{name}={value}"));
    }
    let Some(index) = table::find(method, path) else {
        call.unlisted = Some(format!("{} {path}", method.as_str()));
        return Ok(OPERATIONS.len());
    };
    let known = OPERATIONS[index].path.split('/').zip(path.split('/'));
    call.args = known
        .filter(|(name, _)| name.starts_with('{'))
        .map(|(name, value)| format!("{}={value}", name.trim_matches(['{', '}'])))
        .collect();
    Ok(index)
}

impl Provider for OpenRouter {
    const ID: &'static str = "openrouter-admin";
    const COMMAND_WORDS: &'static [&'static str] = &["openrouter"];
    const DESCRIPTION: &'static str = "Every operation of the OpenRouter API";
    type Args = Words;
    type Capabilities = Table<Operations>;

    fn propose(Words(words): Words, _: bool) -> Result<Proposal<Self>, Usage> {
        let (row, call) = words.map_err(|error| Usage::new(error.to_string()))?;
        Ok(Proposal::row::<Operations>(row, call))
    }
}

impl Rows for Operations {
    type Provider = OpenRouter;
    type Input = Call;
    type Needs = (Http, Clock, Assets);
    type Error = Failed;

    fn rows() -> &'static [Row] {
        &ROWS
    }

    fn run(
        row: &'static Row,
        mut call: Call,
        (http, clock, assets): Self::Needs,
        out: &mut Stdout,
    ) -> Result<(), Failed> {
        let operation = ROWS
            .iter()
            .position(|known| std::ptr::eq(known, row))
            .and_then(|index| OPERATIONS.get(index));
        let writes = operation.is_none_or(Operation::writes);
        send::sort(operation, &mut call);
        let piped = match stdin() {
            Some(mut from) if send::reads_stdin(operation, &call) => {
                let mut bytes = Vec::new();
                from.read_to_end(&mut bytes)
                    .map_err(|error| Failed::words(error.to_string()))?;
                Some(bytes)
            }
            _ => None,
        };
        let mut sending = send::build(
            operation,
            &call,
            send::Input::Run {
                assets: &assets,
                piped,
            },
        )?;
        let turns = operation
            .and_then(|operation| operation.turns)
            .filter(|_| call.all);
        let mut before: Vec<Value> = Vec::new();
        for page in 1.. {
            let request = sending.request()?;
            let response = http
                .stream(request)
                .map_err(|error| Failed::unanswered(&error, writes))?;
            let media = header(&response, "content-type")?;
            let kind = files::essence(media);
            let success = (200..300).contains(&response.status);
            let now_ms = clock.now_unix_millis();
            let download =
                success && operation.is_some_and(|op| op.answers == ["application/octet-stream"]);
            if success && turns.is_none() {
                if let Some(days) = &sending.spend {
                    tell(&days.note(now_ms));
                }
                if !download && kind == "text/event-stream" {
                    return events::receive(operation, &call, &response, &assets, out);
                }
                let json = kind.is_empty() || kind.contains("json");
                let binary = !json && !kind.starts_with("text/");
                if call.save || (call.json && binary) {
                    if json && !download {
                        show::saved_notes(operation, &response.body, &sending.query)?;
                    }
                    return files::save(&response.body, media, &assets, out);
                }
                if !json && !call.json && response.body.info().stored_bytes != Some(0) {
                    return files::copy(files::Reader::new(&response.body), |bytes| {
                        Ok(out.write_all(bytes)?)
                    });
                }
            }
            let mut answer = Answer::read(media, response.body.read_all()?);
            if success && turns.is_none() && call.json && matches!(answer, Answer::Bytes(_)) {
                return files::save(&response.body, media, &assets, out);
            }
            if download {
                return Ok(answer.print(call.json, out)?);
            }
            let mut failed = fail::judge(
                operation,
                writes,
                response.status,
                &response.headers,
                &answer,
                now_ms,
            );
            if let (Some(operation), Answer::Json(value)) = (operation, &answer)
                && (turns.is_some() || failed.as_ref().is_none_or(Failed::has_an_answer))
            {
                if page == 1 {
                    for note in show::notes(
                        operation,
                        value,
                        &sending.query,
                        value["data"]
                            .as_array()
                            .filter(|_| turns.is_none())
                            .map(Vec::len),
                        false,
                    ) {
                        tell(&note);
                    }
                }
                for warning in show::warnings(value) {
                    tell(&warning);
                }
            }
            if let (None, Some(turns), Answer::Json(value)) = (&failed, turns, &mut answer)
                && let Some(all) = value.get_mut("data").and_then(Value::as_array_mut)
            {
                let here = all.len();
                before.append(all);
                let next = show::next(turns, value, &sending.query, here);
                if page < PAGES
                    && let Some((name, text)) = next
                {
                    sending
                        .query
                        .retain(|(known, _)| !show::TURNS.contains(&&**known));
                    sending.query.push((name.to_owned(), text));
                    continue;
                }
                value["data"] = std::mem::take(&mut before).into();
                if let Some((name, text)) = next {
                    tell(&format!(
                        "Stopped after {PAGES} pages. Go on with --{} {text} --all.",
                        name.replace('_', "-")
                    ));
                }
            } else if failed.is_none() && turns.is_some() {
                failed = Some(Failed::answer(
                    "Expected a list in data for --all. Check the individual answer above.",
                ));
            }
            // A failure prints what came with it: part of an answer, or a price.
            if failed.as_ref().is_none_or(Failed::has_an_answer) {
                if matches!(answer, Answer::Json(Value::Null)) {
                    tell(&format!(
                        "OpenRouter answered {}, with nothing in it.",
                        response.status
                    ));
                }
                answer.print(call.json, out)?;
            }
            return failed.map_or(Ok(()), Err);
        }
        Ok(())
    }
}

fn header<'a>(response: &'a StreamedResponse, name: &str) -> Result<&'a str, Failed> {
    let Some(header) = response
        .headers
        .iter()
        .find(|h| h.name.eq_ignore_ascii_case(name))
    else {
        return Ok("");
    };
    std::str::from_utf8(&header.value)
        .map(str::trim)
        .map_err(|error| Failed::answer(&format!("Invalid {name} header: {error}")))
}

fn tell(line: &str) {
    // The kit writes there only for a command that fails, and std has no stderr in a component.
    #[cfg(target_arch = "wasm32")]
    dekopon_provider_sdk::export_bindings::dekopon::stdio::streams::write_stderr(&format!(
        "{line}\n"
    ));
    #[cfg(not(target_arch = "wasm32"))]
    eprintln!("{line}");
}

dekopon_provider_sdk::export!(OpenRouter);
