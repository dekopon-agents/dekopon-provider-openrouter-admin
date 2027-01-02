use dekopon_openrouter_admin_provider::{
    OpenRouter,
    table::{Argument, Kind, Mark, OPERATIONS, Operation, Place, ROWS, Sent},
};
use dekopon_provider_sdk::CommandRunOutcome;
use dekopon_provider_sdk::provider::{self, Header, Request, Response};
use dekopon_provider_sdk_testkit::conformance;
mod https;
use https::{Done, Fixture};
use serde_json::{Map, Value, json};
use std::path::PathBuf;

fn component() -> PathBuf {
    std::env::var_os("DEKOPON_PROVIDER_COMPONENT")
        .expect("build and set DEKOPON_PROVIDER_COMPONENT")
        .into()
}

fn run(line: &[&str]) -> CommandRunOutcome {
    provider::command::<OpenRouter>(
        &line.iter().map(|w| w.to_string()).collect::<Vec<_>>(),
        false,
    )
}

fn proposed(line: &[&str]) -> (String, Value) {
    match run(line) {
        CommandRunOutcome::Proposed {
            capability,
            input,
            secret_use: None,
            ..
        } => (capability.to_string(), input),
        other => panic!("{line:?}: {other:?}"),
    }
}

fn wrong(line: &[&str]) -> String {
    match run(line) {
        CommandRunOutcome::Failed { error } if error.code == "usage" => error.message,
        CommandRunOutcome::Rendered {
            stderr, status: 2, ..
        } => stderr,
        other => panic!("{line:?}: {other:?}"),
    }
}

fn request(method: &str, uri: &str, headers: &[(&str, &str)], body: &str) -> Request {
    let request = headers
        .iter()
        .fold(Request::new(method, uri).unwrap(), |request, (n, v)| {
            request.with_header(Header::text(*n, *v).unwrap())
        });
    if body.is_empty() {
        request
    } else {
        request.with_body(body)
    }
}

fn reply(status: u16, headers: &[(&str, &str)], body: impl Into<Vec<u8>>) -> Response {
    Response {
        status,
        headers: headers
            .iter()
            .map(|(n, v)| Header::text(*n, *v).unwrap())
            .collect(),
        body: body.into(),
    }
}

const NOW: u64 = 1_800_000_000;
const JSON: (&str, &str) = ("content-type", "application/json");

fn exchange(line: &[&str], piped: Option<&[u8]>, all: Vec<(Request, Response)>) -> Done {
    Fixture {
        piped,
        ..Fixture::default()
    }
    .run(line, all)
}

fn get(line: &[&str], uri: &str, body: Value) -> Done {
    exchange(
        line,
        None,
        vec![(
            request("GET", uri, &[], ""),
            reply(200, &[JSON], body.to_string()),
        )],
    )
}

fn sample(argument: &Argument) -> String {
    match argument.choices.first() {
        Some(choice) => choice.as_str().map_or(choice.to_string(), str::to_owned),
        None => match argument.kind {
            Kind::Integer | Kind::Number => "1".into(),
            Kind::Boolean => "true".into(),
            Kind::Json => "{}".into(),
            _ => "x1".into(),
        },
    }
}

fn needed(operation: &Operation) -> Vec<&Argument> {
    let body = operation.sends.first().map_or(&[][..], |body| &body.need);
    let needs = |a: &&Argument| match a.place {
        Place::Body => body.contains(&a.name),
        _ => a.required,
    };
    operation.args.iter().filter(needs).collect()
}

#[test]
fn sizes() {
    let manifest = serde_json::to_string(&provider::manifest::<OpenRouter>().unwrap()).unwrap();
    println!("rows {} describe {} bytes", ROWS.len(), manifest.len());
    assert!(manifest.len() < 1_000_000);
    let id = provider::manifest::<OpenRouter>().unwrap().id;
    let files =
        dekopon_broker_host::skills::read(&id, &std::fs::read(component()).unwrap()).unwrap();
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].path, "openrouter-admin/SKILL.md");
    assert_eq!(
        files[0].bytes,
        include_bytes!("../skills/openrouter-admin/SKILL.md")
    );
    let page = |line: &[&str]| match run(line) {
        CommandRunOutcome::Rendered { stdout, stderr, .. } => stdout + &stderr,
        CommandRunOutcome::Failed { error } => error.message,
        other => panic!("{line:?}: {other:?}"),
    };
    let mut biggest = (0, "");
    for operation in OPERATIONS.iter() {
        let mut line: Vec<&str> = operation.command.split(' ').collect();
        line.push("--help");
        let help = page(&line);
        assert_eq!(help.starts_with("[write]"), operation.writes(), "{line:?}");
        assert!(help.contains("--save"), "{line:?}");
        if operation.args.iter().any(|arg| arg.kind == Kind::File) {
            assert!(
                help.contains("chat-asset:3")
                    && help.contains("--file-name")
                    && help.contains("pipe the bytes")
            );
        }
        for field in operation.takes_secrets() {
            assert!(
                help.contains("Takes a secret in") && help.contains(field),
                "{line:?}"
            );
        }
        for field in operation.gives_secrets() {
            assert!(
                help.contains("Answers with a new secret in") && help.contains(field),
                "{line:?}"
            );
        }
        if operation.marks.contains(&Mark::OpenLink) {
            assert!(help.contains("link that opens without a key"), "{line:?}");
        }
        biggest = biggest.max((help.len(), &operation.command));
    }
    println!("biggest help {biggest:?}");
    let top = page(&["--help"]);
    println!("top {}\n{top}", top.len());
    assert!(top.len() < 2048, "the broker cuts it there");
    assert!(top.contains("endpoints zdr --save") && top.contains("--file chat-asset:3"));
    for operation in OPERATIONS.iter() {
        let group = operation.command.split(' ').next().unwrap();
        assert!(top.split_whitespace().any(|word| word == group), "{group}");
    }
    for line in [
        "keys",
        "keys lst",
        "keys update --help",
        "keys update abc --limti 5",
        "analytics query --help",
        "credits --help",
        "generation --help",
        "usage",
        "keys list --help",
        "byok create --help",
    ] {
        println!(
            "$ openrouter {line}\n{}",
            page(&line.split(' ').collect::<Vec<_>>())
        );
    }
}

#[test]
fn every_operation_is_reachable_by_its_own_action_and_only_that() {
    let lines = include_str!("../api/operations.jsonl").lines();
    assert_eq!(ROWS.len(), lines.clone().count() + 1);
    assert_eq!(OPERATIONS.len(), lines.clone().count());
    for (line, operation) in lines.zip(OPERATIONS.iter()) {
        let raw: Value = serde_json::from_str(line).unwrap();
        let action = format!(
            "openrouter-admin.{}",
            raw["command"].as_str().unwrap().replace(' ', ".")
        );
        let method = raw["method"].as_str().unwrap();
        let mut path = raw["path"].as_str().unwrap().to_owned();
        let mut args = Vec::new();
        let mut headers = Vec::new();
        let mut query = Vec::new();
        let mut body = Map::new();
        let mut piped = None;
        for arg in &operation.args {
            if arg.only.is_some_and(|kind| kind != operation.sends[0].kind)
                || (arg.place == Place::Query
                    && ["after", "after_id", "before_id"].contains(&arg.name.as_str())
                    && operation.command == "files list")
            {
                continue;
            }
            let value = sample(arg);
            if arg.place == Place::Path {
                path = path.replace(&format!("{{{}}}", arg.name), &value);
                args.push(value);
                continue;
            }
            args.extend([format!("--{}", arg.flag), value.clone()]);
            match arg.place {
                Place::Header => headers.push((arg.name.as_str(), value)),
                Place::Query => query.push(format!("{}={value}", arg.name)),
                Place::Body if arg.kind == Kind::File => piped = Some(b"file bytes".as_slice()),
                Place::Body => {
                    body.insert(arg.name.clone(), provider_value(arg));
                }
                Place::Path => unreachable!(),
            }
        }
        if !query.is_empty() {
            path.push('?');
            path.push_str(&query.join("&"));
        }
        let mut api = vec!["api".to_owned(), method.to_owned(), path.clone()];
        for (name, value) in &headers {
            api.extend(["--header".into(), format!("{name}={value}")]);
        }
        let expected = if piped.is_some() {
            api.extend(["--file".into(), "x1".into()]);
            request(
                method,
                &path,
                &[(
                    "content-type",
                    "multipart/form-data; boundary=openrouter-part-0",
                )],
                "--openrouter-part-0\r\ncontent-disposition: form-data; name=\"file\"; filename=\"x1\"\r\ncontent-type: application/octet-stream\r\n\r\nfile bytes\r\n--openrouter-part-0--\r\n",
            )
        } else {
            let mut expected = request(method, &path, &[], "");
            for (name, value) in headers {
                expected.headers.push(Header::text(name, value).unwrap());
            }
            if !body.is_empty() {
                api.extend(["--body".into(), serde_json::to_string(&body).unwrap()]);
                let posted = posted(operation, &path, &body);
                expected.headers.extend(posted.headers);
                expected.body = posted.body;
            }
            expected
        };
        let named = std::iter::once(&operation.command)
            .chain(&operation.also)
            .map(|name| {
                name.split(' ')
                    .map(str::to_owned)
                    .chain(args.clone())
                    .collect::<Vec<_>>()
            });
        for words in named.chain([api]) {
            let mut line: Vec<&str> = words.iter().map(String::as_str).collect();
            assert_eq!(proposed(&line).0, action, "{line:?}");
            line.push("--save");
            let (saving, call) = proposed(&line);
            assert_eq!(saving, action);
            assert_eq!(call["save"], true);
            line.pop();
            let answer =
                json!({"data":[{"url":"https://files.example.invalid/out?signature=made-up"}]});
            for compact in [false, true] {
                if compact {
                    if !operation.marks.contains(&Mark::OpenLink) {
                        continue;
                    }
                    line.push("--json");
                }
                let done = exchange(
                    &line,
                    piped,
                    vec![(expected.clone(), reply(200, &[JSON], answer.to_string()))],
                );
                assert_eq!(done.status, 0, "{line:?}: {}", done.err);
                let printed = if compact {
                    format!("{answer}\n")
                } else {
                    format!("{answer:#}\n")
                };
                assert_eq!(done.out, printed, "{line:?}");
            }
        }
    }
    assert_eq!(
        proposed(&["api", "GET", "/api/v1/brand/new"]).0,
        "openrouter-admin.unlisted"
    );
    assert_eq!(proposed(&["activity"]).0, "openrouter-admin.activity.list");
}

#[test]
fn api_and_param_pass_the_same_checks_as_flags() {
    assert!(wrong(&["generation", "--param", "id"]).contains("NAME=VALUE"));
    assert_eq!(
        proposed(&["keys", "list", "--include-disabled", "--json"]),
        proposed(&["keys", "list", "--include-disabled", "true", "--json"])
    );
    for line in [
        &["api", "GET", "/api/v1/generation"][..],
        &["generation", "get"],
        &["generation"],
    ] {
        assert!(wrong(line).contains("still needed: --id"), "{line:?}");
    }
    let id = json!(["id=gen-1"]);
    for line in [
        &["api", "GET", "/api/v1/generation?id=gen%2D1"][..],
        &["generation", "gen-1"],
        &["generation", "get", "--id", "gen-1"],
        &["generation", "get", "--param", "id=gen-1"],
    ] {
        let (action, input) = proposed(line);
        assert_eq!(
            (action.as_str(), &input["args"]),
            ("openrouter-admin.generation.get", &id),
            "{line:?}"
        );
    }
    assert!(wrong(&["api", "GET", "/api/v1/batches?status=no"]).contains("one of validating"));
    assert!(wrong(&["batches", "list", "--status", "completed,no"]).contains("one of validating"));
}

#[test]
fn standalone_options_never_become_flag_values() {
    for line in [
        "keys update abc --name --help",
        "responses create --model demo --input --help",
        "files create --file -h",
        "guardrails update abc --allowed-models --help",
        "keys update abc --tags --help",
        "keys update abc --limit --help",
        "keys list --offset --help",
        "keys update abc --name --disabled",
        "keys list --workspace-id --all",
    ] {
        let words: Vec<_> = line.split_whitespace().collect();
        let flag = words[words.len() - 2];
        let error = wrong(&words);
        assert!(
            error.contains(&format!("a value is required for '{flag} ")),
            "{line}: {error}"
        );
    }
    let typo = wrong(&["keys", "update", "abc", "--name", "--typo"]);
    assert!(typo.contains("unexpected argument '--typo'"), "{typo}");
    let (_, input) = proposed(&["keys", "update", "abc", "--name=--help"]);
    assert_eq!(input["args"], json!(["hash=abc", "name=--help"]));
    let (_, input) = proposed(&[
        "responses",
        "create",
        "--model",
        "demo",
        "--input",
        "hi",
        "--frequency-penalty",
        "-0.5",
        "--top-k",
        "-1",
    ]);
    for value in ["frequency_penalty=-0.5", "top_k=-1"] {
        assert!(input["args"].as_array().unwrap().contains(&json!(value)));
    }
}

#[test]
fn a_value_is_never_turned_into_another() {
    assert!(wrong(&["keys", "update", "abc", "--disabled", "null"]).contains("true or false"));
    assert!(wrong(&["keys", "update", "abc", "--limit-reset", "hourly"]).contains("one of daily"));
    assert!(wrong(&["keys", "update", "abc", "--limit", "lots"]).contains("a number"));
    assert!(
        wrong(&[
            "keys", "update", "abc", "--limit", "5", "--param", "id=x", "--body", "[]"
        ])
        .contains("must be an object")
    );
    assert!(wrong(&["external-users", "get", "a/b c"]).contains("can't go in a path"));
    let done = exchange(
        &[
            "keys",
            "update",
            "abc",
            "--limit",
            "50",
            "--limit-reset",
            "null",
            "--disabled",
            "false",
        ],
        None,
        vec![(
            request(
                "PATCH",
                "/api/v1/keys/abc",
                &[JSON],
                r#"{"disabled":false,"limit":50,"limit_reset":null}"#,
            ),
            reply(200, &[JSON], r#"{"data":{"hash":"abc","limit":50}}"#),
        )],
    );
    assert_eq!(
        (done.status, done.out.as_str()),
        (
            0,
            "{\n  \"data\": {\n    \"hash\": \"abc\",\n    \"limit\": 50\n  }\n}\n"
        ),
        "{}",
        done.err
    );
}

#[test]
fn help_shows_what_is_two_groups_down_and_all_of_a_long_flag() {
    let page = |line: &[&str]| match run(line) {
        CommandRunOutcome::Rendered {
            stdout, status: 0, ..
        } => stdout,
        other => panic!("{line:?}: {other:?}"),
    };
    let groups = page(&["guardrails", "--help"]);
    println!("{groups}");
    assert!(groups.contains("budget list") && groups.contains("budget set [write]"));
    let whole = page(&["messages", "create", "--shape", "tools"]);
    println!("{} bytes", whole.len());
    assert!(whole.contains("web_search_20260209") && !whole.contains('…'));
    assert!(wrong(&["messages", "create", "--shape", "tolls"]).contains("no flag --tolls"));
}

#[test]
fn a_model_is_taken_as_two_words_or_one() {
    let a = proposed(&["models", "prices", "some/model"]);
    assert_eq!(a, proposed(&["models", "endpoints", "some", "model"]));
    assert_eq!(a.0, "openrouter-admin.models.endpoints");
}

fn holding(path: &str, list: bool) -> Value {
    let inside = match path.split_once('.') {
        Some((word, rest)) => json!({ word: holding(rest, false) }),
        None if ["headers", "config"].contains(&path) => json!({ path: {"X-Api-Key": "s-1"} }),
        None => json!({ path: "s-1" }),
    };
    if list { json!([inside]) } else { inside }
}

fn posted(operation: &Operation, path: &str, body: &Map<String, Value>) -> Request {
    let (media, bytes) = if operation.sends[0].kind == Sent::Form {
        let pairs = body
            .iter()
            .map(|(name, value)| format!("{name}={}", value.as_str().unwrap()));
        (
            "application/x-www-form-urlencoded",
            pairs.collect::<Vec<_>>().join("&").replace(':', "%3A"),
        )
    } else {
        (JSON.1, Value::Object(body.clone()).to_string())
    };
    request(
        operation.method.as_str(),
        path,
        &[("content-type", media)],
        &bytes,
    )
}

#[test]
fn a_secret_is_sent_as_typed() {
    let mut sent = Vec::new();
    for operation in OPERATIONS.iter() {
        for field in operation.takes_secrets() {
            let top = field.split('.').next().unwrap();
            let argument = operation.args.iter().find(|a| a.name == top).unwrap();
            let value = match field.split_once('.') {
                Some((_, rest)) => holding(rest, argument.shape.starts_with('[')),
                None if argument.kind == Kind::Json => json!({"secretKey": "s-1"}),
                None => json!("s-1"),
            };
            let (mut places, mut flags, mut body) = (Vec::new(), Vec::new(), Map::new());
            let mut path = operation.path.clone();
            for a in &operation.args {
                let needed = needed(operation).iter().any(|need| need.name == a.name);
                if a.place == Place::Path {
                    path = path.replace(&format!("{{{}}}", a.name), "x1");
                    places.push("x1".to_owned());
                } else if a.name == top || needed {
                    let one = if a.name == top {
                        value.clone()
                    } else {
                        provider_value(a)
                    };
                    let text = one.as_str().map_or(one.to_string(), str::to_owned);
                    flags.extend([format!("--{}", a.flag), text]);
                    body.insert(a.name.clone(), one);
                }
            }
            let expected = posted(operation, &path, &body);
            assert!(String::from_utf8_lossy(&expected.body).contains("s-1"));
            let whole = Value::Object(body).to_string();
            let named = || {
                operation
                    .command
                    .split(' ')
                    .map(str::to_owned)
                    .chain(places.clone())
            };
            for line in [
                named().chain(flags.clone()).collect::<Vec<_>>(),
                named().chain(["--body".into(), whole.clone()]).collect(),
                ["api", operation.method.as_str(), &path, "--body", &whole]
                    .map(str::to_owned)
                    .to_vec(),
            ] {
                let line: Vec<&str> = line.iter().map(String::as_str).collect();
                let answered = vec![(expected.clone(), reply(200, &[JSON], "{}"))];
                let done = exchange(&line, None, answered);
                assert_eq!(done.status, 0, "{line:?}: {}", done.err);
            }
            sent.push(format!("{} {field}", operation.command));
        }
    }
    println!("{sent:#?}");
    for header in ["Authorization=Bearer x", "X-API-Key=x", "cOoKie=x"] {
        for line in [
            &["models", "count", "--header", header][..],
            &["api", "GET", "/api/v1/models/count", "--header", header],
            &["api", "GET", "/api/v1/brand/new", "--header", header],
        ] {
            assert!(wrong(line).contains("adds itself"));
        }
    }
}

fn provider_value(argument: &Argument) -> Value {
    let text = sample(argument);
    match argument.kind {
        Kind::Json | Kind::Boolean | Kind::Integer | Kind::Number => {
            serde_json::from_str(&text).unwrap()
        }
        Kind::Strings => json!([text]),
        _ => json!(text),
    }
}

#[test]
fn an_answer_is_printed_whole_with_the_secret_or_the_link_in_it() {
    let key = "made-up-new-key";
    let mut answers = 0;
    for operation in OPERATIONS.iter() {
        for field in operation.gives_secrets() {
            answers += 1;
            let body: Map<String, Value> = needed(operation)
                .iter()
                .map(|a| (a.name.clone(), provider_value(a)))
                .collect();
            let answer = field
                .rsplit('.')
                .fold(json!(key), |inside, word| json!({ word: inside }));
            let text = Value::Object(body.clone()).to_string();
            let line = [
                "api",
                operation.method.as_str(),
                &operation.path,
                "--body",
                &text,
                "--json",
            ];
            for (line, printed) in [
                (&line[..5], format!("{answer:#}\n")),
                (&line, format!("{answer}\n")),
            ] {
                let done = exchange(
                    line,
                    None,
                    vec![(
                        posted(operation, &operation.path, &body),
                        reply(200, &[JSON], answer.to_string()),
                    )],
                );
                assert_eq!((done.out, done.err), (printed, String::new()));
            }
        }
    }
    assert!(answers > 0);
    for (line, uri, answer) in [
        (
            &["videos", "get", "v1", "--json"][..],
            "/api/v1/videos/v1",
            json!({"id": "v1", "status": "completed", "urls": ["https://files.example.invalid/out/s-1"]}),
        ),
        (
            &["observability", "destinations", "list", "--json"],
            "/api/v1/observability/destinations",
            json!({"data": [{"name": "one", "config": {"secretKey": "s-1", "headers": {"x": "s-1"}}}]}),
        ),
    ] {
        let done = get(line, uri, answer.clone());
        assert_eq!(done.out, format!("{answer}\n"), "{}", done.err);
        let done = get(&line[..line.len() - 1], uri, answer.clone());
        assert_eq!(done.out, format!("{answer:#}\n"), "{}", done.err);
    }
}

#[test]
fn a_field_of_the_body_is_held_to_the_same_as_its_flag() {
    let part = |name: &str, text: &str| {
        format!(
            "--openrouter-part-0\r\ncontent-disposition: form-data; name=\"{name}\"\r\n\r\n{text}\r\n"
        )
    };
    let form = (
        "content-type",
        "multipart/form-data; boundary=openrouter-part-0",
    );
    let sound = "https://example.invalid/a.wav";
    let whole = format!(r#"{{"model":"m","source_url":"{sound}"}}"#);
    let words = ["audio", "transcriptions", "create"];
    for (line, parts) in [
        (
            [&words[..], &["--model", "m", "--source-url", sound]].concat(),
            [part("model", "m"), part("source_url", sound)],
        ),
        (
            [&words[..], &["--body", &whole]].concat(),
            [part("model", "m"), part("source_url", sound)],
        ),
        (
            [
                &words[..],
                &["--body", r#"{"model":"m"}"#, "--source-url", sound],
            ]
            .concat(),
            [part("model", "m"), part("source_url", sound)],
        ),
        (
            [
                "api",
                "POST",
                "/api/v1/audio/transcriptions",
                "--body",
                &whole,
            ]
            .to_vec(),
            [part("model", "m"), part("source_url", sound)],
        ),
    ] {
        let body = parts.concat() + "--openrouter-part-0--\r\n";
        let done = exchange(
            &line,
            None,
            vec![(
                request("POST", "/api/v1/audio/transcriptions", &[form], &body),
                reply(200, &[JSON], r#"{"text":"hi"}"#),
            )],
        );
        assert_eq!(done.status, 0, "{line:?}: {}", done.err);
    }
    for (line, says) in [
        (
            [&words[..], &["--body", &whole, "--input-audio", "{}"]].concat(),
            "--input-audio and --source-url are two ways",
        ),
        (
            [&words[..], &["--body", r#"{"model":"m","file":"a.wav"}"#]].concat(),
            "a file goes in by --file NAME",
        ),
        (
            [
                "keys",
                "update",
                "abc",
                "--body",
                r#"{"limit_reset":"hourly"}"#,
            ]
            .to_vec(),
            "limit_reset in --body takes one of daily",
        ),
        (
            [
                "api",
                "PATCH",
                "/api/v1/keys/abc",
                "--body",
                r#"{"limit":"lots"}"#,
            ]
            .to_vec(),
            "limit in --body takes a number",
        ),
        (
            ["keys", "update", "abc", "--body", r#"{"disabled":null}"#].to_vec(),
            "disabled in --body takes a value, not null",
        ),
    ] {
        let said = wrong(&line);
        assert!(said.contains(says), "{line:?}: {said}");
    }
    let newer = r#"{"brand_new":[1]}"#;
    let done = exchange(
        &["keys", "update", "abc", "--body", newer],
        None,
        vec![(
            request("PATCH", "/api/v1/keys/abc", &[JSON], newer),
            reply(200, &[JSON], "{}"),
        )],
    );
    assert_eq!(done.status, 0, "{}", done.err);
}

#[test]
fn a_long_list_of_values_is_short_in_help_and_whole_when_asked_for() {
    for operation in OPERATIONS.iter() {
        for argument in operation.args.iter().filter(|a| a.choices.len() > 30) {
            let words: Vec<&str> = operation.command.split(' ').collect();
            let flag = format!("--{}", argument.flag);
            let page = |more: &[&str]| match run(&[&words[..], more].concat()) {
                CommandRunOutcome::Rendered {
                    stdout, status: 0, ..
                } => stdout,
                other => panic!("{words:?} {more:?}: {other:?}"),
            };
            let help = page(&["--help"]);
            let last = argument.choices.last().unwrap().as_str().unwrap();
            assert!(help.contains("in all: --shape") && !help.contains(last));
            let all = page(&["--shape", &argument.flag]);
            let each: Vec<&str> = argument
                .choices
                .iter()
                .map(|choice| choice.as_str().unwrap())
                .collect();
            assert_eq!(all.trim(), each.join(", "));
            let short = format!(
                "{}, … ({} in all: --shape {})",
                each[..5].join(", "),
                each.len(),
                argument.flag
            );
            assert!(help.contains(&short));
            let said = wrong(&[&words[..], &[&flag, "no-such-value"]].concat());
            println!("{} bytes of help; {said}", help.len());
            assert!(said.contains("one of ") && said.contains(&short) && said.len() < 300);
        }
    }
}

#[test]
fn each_kind_of_body_and_query_is_sent_as_openrouter_reads_it() {
    let done = exchange(
        &[
            "batches",
            "list",
            "--status",
            "completed,failed",
            "--status",
            "expired",
        ],
        None,
        vec![(
            request(
                "GET",
                "/api/v1/batches?status=completed&status=failed&status=expired",
                &[],
                "",
            ),
            reply(200, &[JSON], r#"{"data":[]}"#),
        )],
    );
    assert_eq!(done.status, 0, "{}", done.err);

    let part = |name: &str, more: &str, text: &str| {
        format!(
            "--openrouter-part-0\r\ncontent-disposition: form-data; name=\"{name}\"{more}\r\n\r\n{text}\r\n"
        )
    };
    let body = [
        part("keyterms[]", "", "one"),
        part("keyterms[]", "", "two"),
        part("model", "", "m"),
        part(
            "file",
            "; filename=\"a.wav\"\r\ncontent-type: application/octet-stream",
            "sound",
        ),
        "--openrouter-part-0--\r\n".to_owned(),
    ]
    .concat();
    let line = [
        "audio",
        "transcriptions",
        "create",
        "--file",
        "a.wav",
        "--keyterms",
        "one,two",
        "--model",
        "m",
    ];
    let form = (
        "content-type",
        "multipart/form-data; boundary=openrouter-part-0",
    );
    let done = exchange(
        &line,
        Some(b"sound"),
        vec![(
            request("POST", "/api/v1/audio/transcriptions", &[form], &body),
            reply(200, &[JSON], r#"{"text":"hi"}"#),
        )],
    );
    assert_eq!(done.status, 0, "{}", done.err);
    assert!(
        wrong(&["audio", "transcriptions", "create", "--model", "m"])
            .contains("still needed: --input-audio")
    );
}

#[test]
fn a_new_app_stays_hidden_unless_the_command_says_public() {
    for (more, visibility) in [
        (&[][..], "hidden"),
        (&["--x-openrouter-app-visibility", "public"][..], "public"),
    ] {
        let line = [
            &[
                "models",
                "count",
                "--http-referer",
                "https://example.invalid",
            ][..],
            more,
        ]
        .concat();
        let headers = [
            ("http-referer", "https://example.invalid"),
            ("x-openrouter-app-visibility", visibility),
        ];
        let done = exchange(
            &line,
            None,
            vec![(
                request("GET", "/api/v1/models/count", &headers, ""),
                reply(200, &[JSON], "{}"),
            )],
        );
        assert_eq!(done.status, 0, "{}", done.err);
    }
}

#[test]
fn each_refusal_says_what_kind_it_is() {
    let answer = |status: u16, headers: &[(&str, &str)], body: Value| {
        let headers = [&[JSON][..], headers].concat();
        let done = exchange(
            &["keys", "delete", "abc"],
            None,
            vec![(
                request("DELETE", "/api/v1/keys/abc", &[], ""),
                reply(status, &headers, body.to_string()),
            )],
        );
        println!("[{}] {}", done.status, done.err.trim());
        assert_eq!(done.out, "");
        (done.status, done.err)
    };
    let error = |message: &str, metadata: Value| json!({"error": {"code": 1, "message": message, "metadata": metadata}});
    let reset = ((NOW + 90) * 1000).to_string();
    for (status, headers, body, exit, says) in [
        (
            401,
            &[][..],
            error("No API key in the Authorization header", json!({})),
            1,
            "No login reached",
        ),
        (
            401,
            &[],
            error("API key expired", json!({})),
            1,
            "expired or deleted",
        ),
        (
            402,
            &[],
            error("Insufficient credits", json!({})),
            1,
            "out of credit",
        ),
        (
            402,
            &[("retry-after", "7")],
            error(
                "Busy",
                json!({"limit_source": "openrouter_in_flight_budget"}),
            ),
            75,
            "Wait 7 seconds",
        ),
        (
            403,
            &[],
            error(
                "Management key does not have permission for this request",
                json!({}),
            ),
            1,
            "may not do that",
        ),
        (
            403,
            &[],
            error("This needs an Enterprise plan", json!({})),
            1,
            "plan doesn't include",
        ),
        (
            403,
            &[],
            error(
                "Limit exceeded",
                json!({"limit_source": "openrouter_key_limit", "resets_at": "2027-01-01T00:00:00Z"}),
            ),
            1,
            "starts over at 2027-01-01",
        ),
        (404, &[], error("Not found", json!({})), 1, "a wrong id"),
        (
            429,
            &[("x-ratelimit-reset", reset.as_str())],
            error("Rate limit exceeded", json!({})),
            75,
            "Wait 90 seconds",
        ),
        (
            429,
            &[("x-should-retry", "false")],
            error("Slow down", json!({})),
            75,
            "not to repeat it",
        ),
        (
            502,
            &[],
            error("Bad gateway", json!({})),
            5,
            "may have taken effect",
        ),
        (
            302,
            &[("location", "https://cdn.example.invalid/x?[redacted]")],
            json!(null),
            1,
            "is at https://cdn.example.invalid/x?[redacted]. Dekopon took the signature out",
        ),
        (
            302,
            &[("location", "https://cdn.example.invalid/x")],
            json!(null),
            1,
            "is at https://cdn.example.invalid/x, where this command can't follow",
        ),
    ] {
        let done = answer(status, headers, body);
        assert!(done.0 == exit && done.1.contains(says), "{done:?}");
    }
    let done = exchange(
        &[
            "credits",
            "purchases",
            "create",
            "--idempotency-key",
            "k",
            "--credit-amount-usd",
            "10",
        ],
        None,
        vec![(
            request(
                "POST",
                "/api/v1/credits/purchases",
                &[("idempotency-key", "k"), JSON],
                r#"{"credit_amount_usd":"10"}"#,
            ),
            reply(402, &[JSON], r#"{"title":"Payment required","setup":"x"}"#),
        )],
    );
    println!("[{}] {}{}", done.status, done.err, done.out);
    assert!(done.err.contains("nothing was bought") && done.out.contains("setup"));
}

#[test]
fn an_error_inside_a_good_answer_is_a_failure() {
    let line = [
        "chat",
        "completions",
        "create",
        "--model",
        "m",
        "--messages",
        "[]",
    ];
    let sent = || {
        request(
            "POST",
            "/api/v1/chat/completions",
            &[JSON],
            r#"{"messages":[],"model":"m"}"#,
        )
    };
    let stream = "data: {\"choices\":[{\"delta\":{\"content\":\"par\"}}]}\n\n: OPENROUTER PROCESSING\n\ndata: {\"error\":{\"code\":502,\"message\":\"Provider went away\"},\"choices\":[{\"finish_reason\":\"error\"}]}\n\n";
    for (media, body) in [
        (
            "application/json",
            r#"{"error":{"code":502,"message":"Provider went away"}}"#,
        ),
        (
            "application/json",
            r#"{"choices":[{"message":{"content":"par"},"finish_reason":"error","error":{"message":"Provider went away"}}]}"#,
        ),
        ("text/event-stream", stream),
    ] {
        let done = exchange(
            &line,
            None,
            vec![(sent(), reply(200, &[("content-type", media)], body))],
        );
        println!("[{}] {}{}", done.status, done.err, done.out);
        assert!(
            done.status == 1 && done.err.contains("Provider went away") && !done.out.is_empty()
        );
    }
    let done = exchange(
        &[&line[..], &["--json"]].concat(),
        None,
        vec![(
            sent(),
            reply(
                200,
                &[("content-type", "text/event-stream")],
                "data: {\"id\":1}\r\n\r\ndata: new event\r\n\r\ndata: [DONE]",
            ),
        )],
    );
    assert_eq!(done.out.lines().count(), 1);
    let printed: Value = serde_json::from_str(&done.out).unwrap();
    assert_eq!(printed["events"], json!([{"id": 1}, "new event"]));
    let done = get(
        &["videos", "get", "v"],
        "/api/v1/videos/v",
        json!({"id": "v", "status": "failed", "error": "too long"}),
    );
    assert_eq!(done.status, 0, "{}", done.err);
    let ok = r#"{"id":"r","status":"completed","error":null,"output":[]}"#;
    let done = exchange(
        &["responses", "create", "--model", "m"],
        None,
        vec![(
            request("POST", "/api/v1/responses", &[JSON], r#"{"model":"m"}"#),
            reply(200, &[JSON], ok),
        )],
    );
    assert_eq!(done.status, 0, "{}", done.err);
}

#[test]
fn a_list_says_what_it_leaves_out_and_all_gets_every_page() {
    let unexpected = json!({"data":{"other":"shape"}});
    let done = get(
        &["keys", "list", "--all", "--json"],
        "/api/v1/keys",
        unexpected.clone(),
    );
    assert_eq!(done.status, 1);
    assert!(done.err.contains("Expected a list in data"));
    assert_eq!(done.out, format!("{unexpected}\n"));
    let page = |from: usize, count: usize| json!({"data": (from..from + count).map(|n| json!({"hash": n, "limit": null})).collect::<Vec<_>>()});
    let done = get(&["keys", "list"], "/api/v1/keys", page(0, 100));
    println!("{}", done.err);
    assert!(
        done.err.contains("add --offset 100, or --all")
            && done.err.contains("default workspace only")
    );
    let one = |offset: usize, count: usize| {
        let uri = if offset == 0 {
            "/api/v1/keys".to_owned()
        } else {
            format!("/api/v1/keys?offset={offset}")
        };
        let mut answer = page(offset, count);
        answer["meta"] = json!({"warnings": [format!("offset {offset}")]});
        (
            request("GET", &uri, &[], ""),
            reply(200, &[JSON], answer.to_string()),
        )
    };
    let done = exchange(
        &["keys", "list", "--all", "--json"],
        None,
        vec![one(0, 100), one(100, 100), one(200, 3)],
    );
    let all: Value = serde_json::from_str(&done.out).unwrap();
    assert_eq!(
        (
            done.status,
            all["data"].as_array().unwrap().len(),
            &all["data"][202]["hash"]
        ),
        (0, 203, &json!(202)),
        "{}",
        done.err
    );
    assert!(
        !done.err.contains("more:") && all["data"][0]["limit"].is_null(),
        "{}",
        done.err
    );
    assert_eq!(done.err.matches("default workspace only").count(), 1);
    for offset in [0, 100, 200] {
        let warning = format!("OpenRouter warns: offset {offset}");
        assert_eq!(done.err.matches(&warning).count(), 1, "{}", done.err);
    }
    let done = get(
        &["containers", "files", "list", "c"],
        "/api/v1/containers/c/files",
        json!({"data": [], "has_more": true, "last_id": "f9"}),
    );
    assert!(done.err.contains("--after f9"), "{}", done.err);
    let done = get(
        &["organization", "members", "list"],
        "/api/v1/organization/members",
        json!({"data": [{"id": "a"}], "total_count": 3}),
    );
    assert!(done.err.contains("1 of 3 here"), "{}", done.err);
}

#[test]
fn an_empty_batch_page_keeps_its_warnings_even_if_the_next_request_fails() {
    let uri = "/api/v1/batches/b1/results";
    let results = |second: Response| {
        let first = json!({
            "data": [], "next_cursor": "page2", "warnings": ["missing results"], "truncated": true
        });
        let done = exchange(
            &["batches", "results", "b1", "--all", "--json"],
            None,
            vec![
                (
                    request("GET", uri, &[], ""),
                    reply(200, &[JSON], first.to_string()),
                ),
                (
                    request("GET", &format!("{uri}?cursor=page2"), &[], ""),
                    second,
                ),
            ],
        );
        assert!(
            done.err.contains("OpenRouter warns: missing results"),
            "{}",
            done.err
        );
        assert!(
            done.err.contains("OpenRouter cut this short"),
            "{}",
            done.err
        );
        done
    };
    let last = json!({"data": [{"custom_id": "result2"}]});
    let done = results(reply(200, &[JSON], last.to_string()));
    assert_eq!(done.status, 0, "{}", done.err);
    assert_eq!(serde_json::from_str::<Value>(&done.out).unwrap(), last);

    let done = results(reply(
        503,
        &[JSON],
        r#"{"error":{"message":"Results unavailable"},"warnings":"incomplete batch"}"#,
    ));
    assert_eq!(done.status, 75, "{}", done.err);
    assert!(done.err.contains("OpenRouter warns: incomplete batch"));
    assert!(
        done.err.contains("503: Results unavailable"),
        "{}",
        done.err
    );
    assert!(done.out.is_empty());
}

#[test]
fn empty_pages_count_toward_the_page_limit() {
    let uri = "/api/v1/batches/b1/results?limit=1";
    let pages = (1..=20)
        .map(|page| {
            let request = request("GET", &format!("{uri}&cursor=c{page}"), &[], "");
            let answer = json!({"data": [], "next_cursor": format!("c{}", page + 1)});
            (request, reply(200, &[JSON], answer.to_string()))
        })
        .collect();
    let done = exchange(
        &["api", "GET", &format!("{uri}&cursor=c1"), "--all"],
        None,
        pages,
    );
    assert_eq!(done.status, 0, "{}", done.err);
    assert!(
        done.err
            .contains("Stopped after 20 pages. Go on with --cursor c21 --all."),
        "{}",
        done.err
    );
}

#[test]
fn an_empty_page_needs_a_next_cursor_and_respects_has_more_false() {
    let uri = "/api/v1/batches/b1/results";
    let hint = get(
        &["api", "GET", uri],
        uri,
        json!({"data": [], "next_cursor": "page2"}),
    );
    assert!(
        hint.err.contains("add --cursor page2, or --all"),
        "{}",
        hint.err
    );
    for last in [
        json!({"data": []}),
        json!({"data": [], "next_cursor": ""}),
        json!({"data": [], "next_cursor": "page2", "has_more": false}),
    ] {
        let done = get(
            &["batches", "results", "b1", "--all", "--json"],
            uri,
            last.clone(),
        );
        assert_eq!(done.status, 0, "{}", done.err);
        assert_eq!(serde_json::from_str::<Value>(&done.out).unwrap(), last);
        assert!(done.err.is_empty(), "{}", done.err);
    }
}

#[test]
fn the_next_page_is_asked_for_the_way_the_list_answers() {
    let files = "/api/v1/files";
    let version = ("anthropic-version", "2023-06-01");
    let asks = ["files", "list", "--limit", "1"];
    for (more, header, pages) in [
        (
            &[][..],
            None,
            [
                (
                    "limit=1",
                    json!({"_shape": "openrouter", "cursor": "c1", "last_id": "f1"}),
                ),
                (
                    "limit=1&cursor=c1",
                    json!({"_shape": "openrouter", "cursor": "c2", "last_id": "f2"}),
                ),
                (
                    "limit=1&cursor=c2",
                    json!({"_shape": "openrouter", "cursor": null, "last_id": "f3"}),
                ),
            ],
        ),
        (
            &["--after", "f0"],
            None,
            [
                (
                    "limit=1&after=f0",
                    json!({"_shape": "openrouter", "cursor": "c1", "last_id": "f1"}),
                ),
                (
                    "limit=1&cursor=c1",
                    json!({"_shape": "openrouter", "cursor": "c2", "last_id": "f2"}),
                ),
                (
                    "limit=1&cursor=c2",
                    json!({"_shape": "openrouter", "cursor": null, "last_id": "f3"}),
                ),
            ],
        ),
        (
            &["--after", "f0"],
            None,
            [
                (
                    "limit=1&after=f0",
                    json!({"_shape": "openai", "last_id": "f1"}),
                ),
                (
                    "limit=1&after=f1",
                    json!({"_shape": "openai", "last_id": "f2"}),
                ),
                (
                    "limit=1&after=f2",
                    json!({"_shape": "openai", "last_id": "f3"}),
                ),
            ],
        ),
        (
            &["--anthropic-version", version.1],
            Some(version),
            [
                ("limit=1", json!({"_shape": "anthropic", "last_id": "f1"})),
                (
                    "limit=1&after_id=f1",
                    json!({"_shape": "anthropic", "last_id": "f2"}),
                ),
                (
                    "limit=1&after_id=f2",
                    json!({"_shape": "anthropic", "last_id": "f3"}),
                ),
            ],
        ),
        (
            &["--anthropic-version", version.1, "--before-id", "f9"],
            Some(version),
            [
                (
                    "limit=1&before_id=f9",
                    json!({"_shape": "anthropic", "first_id": "f8", "last_id": "f8"}),
                ),
                (
                    "limit=1&before_id=f8",
                    json!({"_shape": "anthropic", "first_id": "f7", "last_id": "f7"}),
                ),
                (
                    "limit=1&before_id=f7",
                    json!({"_shape": "anthropic", "first_id": "f6", "last_id": "f6"}),
                ),
            ],
        ),
    ] {
        let headers: Vec<(&str, &str)> = header.into_iter().collect();
        let sent: Vec<_> = pages
            .iter()
            .enumerate()
            .map(|(n, (query, answer))| {
                let mut answer = answer.clone();
                answer["data"] = json!([{"id": n}]);
                answer["has_more"] = json!(n < 2);
                (
                    request("GET", &format!("{files}?{query}"), &headers, ""),
                    reply(200, &[JSON], answer.to_string()),
                )
            })
            .collect();
        let one = exchange(&[&asks[..], more].concat(), None, vec![sent[0].clone()]);
        println!("{}", one.err.trim());
        let (name, next) = pages[1]
            .0
            .trim_start_matches("limit=1&")
            .split_once('=')
            .unwrap();
        let flag = format!("add --{} {next}", name.replace('_', "-"));
        assert!(one.err.contains(&flag), "{more:?}: {}", one.err);
        let done = exchange(
            &[&asks[..], more, &["--all", "--json"]].concat(),
            None,
            sent,
        );
        let all: Value = serde_json::from_str(&done.out).unwrap();
        assert_eq!(
            all["data"],
            json!([{"id": 0}, {"id": 1}, {"id": 2}]),
            "{}",
            done.err
        );
        assert!(!done.err.contains("more:"), "{}", done.err);
    }
}

#[test]
fn who_spent_most_is_one_command() {
    let range = r#"{"start":"2026-12-21T00:00:00Z","end":"2026-12-28T00:00:00Z"}"#;
    let order = r#"{"field":"total_usage","direction":"desc"}"#;
    let body = format!(
        r#"{{"dimensions":["user"],"metrics":["total_usage"],"order_by":{order},"time_range":{range}}}"#
    );
    let answer = json!({"data": {"data": [{"user": "u", "total_usage": 3.5}], "metadata": {"truncated": true}}});
    for name in ["usage", "spend", "analytics query"] {
        let mut line: Vec<&str> = name.split(' ').collect();
        line.extend([
            "--metrics",
            "total_usage",
            "--dimensions",
            "user",
            "--time-range",
            range,
            "--order-by",
            order,
        ]);
        let (capability, input) = proposed(&line);
        assert_eq!(capability, "openrouter-admin.analytics.query");
        let mut sent: Value = json!({});
        for pair in input["args"].as_array().unwrap() {
            let (name, _) = pair.as_str().unwrap().split_once('=').unwrap();
            sent[name] = serde_json::from_str::<Value>(&body).unwrap()[name].clone();
        }
        let done = exchange(
            &line,
            None,
            vec![(
                request(
                    "POST",
                    "/api/v1/analytics/query",
                    &[JSON],
                    &sent.to_string(),
                ),
                reply(200, &[JSON], answer.to_string()),
            )],
        );
        assert!(
            done.status == 0 && done.err.contains("partial"),
            "{}",
            done.err
        );
        assert!(done.err.contains("2026-12-21 through 2026-12-27 UTC"));
        assert!(done.err.contains("today excluded"));
    }
}

#[test]
fn spend_rounds_out_to_the_utc_days_it_reports() {
    let range = r#"{"start":"2027-01-08T15:54:00Z","end":"2027-01-15T08:00:00Z"}"#;
    for (command, dimension) in [
        ("usage", "user"),
        ("spend", "api_key_id"),
        ("analytics query", "model"),
    ] {
        let mut line: Vec<_> = command.split(' ').collect();
        let mut body = json!({
            "metrics": ["total_usage"], "dimensions": [dimension],
            "time_range": {"start": "2027-01-08T00:00:00Z", "end": "2027-01-16T00:00:00Z"},
            "filters": [{"field":"workspace","operator":"eq","value":"demo"}]
        });
        let sent = body.to_string();
        body["time_range"] = serde_json::from_str(range).unwrap();
        if command == "usage" {
            body["time_range"] = json!({});
            line.extend(["--time-range", range]);
        }
        line.extend(["--body", "-", "--json"]);
        let answer = json!({"data": {"data": [{dimension: "demo", "total_usage": 3.5}], "metadata": {"truncated": true}}});
        let done = exchange(
            &line,
            Some(body.to_string().as_bytes()),
            vec![(
                request("POST", "/api/v1/analytics/query", &[JSON], &sent),
                reply(200, &[JSON], answer.to_string()),
            )],
        );
        assert_eq!(done.status, 0, "{}", done.err);
        assert_eq!(done.out.lines().count(), 1);
        assert_eq!(serde_json::from_str::<Value>(&done.out).unwrap(), answer);
        assert!(done.err.contains("whole UTC days"), "{}", done.err);
        assert!(done.err.contains("2027-01-08 through 2027-01-15 UTC"));
        assert!(done.err.contains("today included so far"));
        assert!(done.err.contains("partial"));
    }
}

#[test]
fn usage_help_explains_which_days_count() {
    let CommandRunOutcome::Rendered { stdout, .. } = run(&["usage", "--help"]) else {
        panic!("missing usage help")
    };
    let stdout = &stdout[..stdout.floor_char_boundary(2048)];
    assert!(stdout.contains("whole UTC days"), "{stdout}");
    assert!(stdout.contains("without --granularity"));
    assert!(stdout.contains("exclusive"));
    assert!(stdout.contains("including today"));
}

#[test]
fn spend_rounds_in_utc_only_for_explicit_spend_rankings() {
    let query = json!({
        "metrics": ["credits_usage"], "dimensions": ["model"],
        "time_range": {"start": "2024-03-01T01:00:00+02:00", "end": "2024-03-01T00:00:00.001Z"}
    });
    for (field, value) in [
        ("granularity", json!("hour")),
        ("dimensions", json!(["provider"])),
        ("metrics", json!(["request_count"])),
        ("time_range", Value::Null),
        ("dimensions", json!(["user", "model"])),
    ] {
        let mut body = query.clone();
        if value.is_null() {
            body.as_object_mut().unwrap().remove(field);
        } else {
            body[field] = value;
        }
        let input = body.to_string();
        let ranking = body["dimensions"] == json!(["user", "model"]);
        if ranking {
            body["time_range"] =
                json!({"start":"2024-02-29T00:00:00Z", "end":"2024-03-02T00:00:00Z"});
        }
        let done = exchange(
            &["spend", "--body", &input],
            None,
            vec![(
                request(
                    "POST",
                    "/api/v1/analytics/query",
                    &[JSON],
                    &body.to_string(),
                ),
                reply(200, &[JSON], r#"{"data":{"data":[]}}"#),
            )],
        );
        assert_eq!(done.status, 0, "{}", done.err);
        if ranking {
            assert!(done.err.contains("2024-02-29 through 2024-03-01 UTC"));
        } else {
            assert!(done.err.is_empty(), "{}", done.err);
        }
    }
}

#[test]
fn rounding_cannot_turn_an_invalid_range_into_a_day_of_spend() {
    for (start, cause) in [
        ("2027-01-15T12:00:00Z", "start earlier than its end"),
        ("2027-02-30", "day"),
    ] {
        let range = json!({"start": start, "end": "2027-01-15T08:00:00Z"});
        let error = wrong(&[
            "usage",
            "--dimensions",
            "user",
            "--metrics",
            "total_usage",
            "--time-range",
            &range.to_string(),
        ]);
        assert!(
            error.contains("--time-range") && error.contains(cause),
            "{error}"
        );
    }
}

#[test]
fn an_answer_that_is_not_json_can_still_be_had_as_json() {
    let sound = ("content-type", "audio/mpeg");
    let line = [
        "audio", "speech", "create", "--model", "m", "--input", "hi", "--voice", "v",
    ];
    let sent = || {
        request(
            "POST",
            "/api/v1/audio/speech",
            &[JSON],
            r#"{"input":"hi","model":"m","voice":"v"}"#,
        )
    };
    let done = exchange(&line, None, vec![(sent(), reply(200, &[sound], "sound"))]);
    assert_eq!(
        (done.status, done.out.as_str()),
        (0, "sound"),
        "{}",
        done.err
    );
    let done = exchange(
        &[&line[..], &["--json"]].concat(),
        None,
        vec![(sent(), reply(200, &[sound], "sound"))],
    );
    println!("{}", done.out);
    let said: Value = serde_json::from_str(&done.out).unwrap();
    assert!(said["bytes"] == 5 && said["saved"] == true, "{said}");
    let markdown = || {
        (
            request("GET", "/api/alpha/3d", &[], ""),
            reply(200, &[("content-type", "text/markdown")], "# 3D"),
        )
    };
    assert_eq!(
        exchange(&["alpha", "3d", "guide"], None, vec![markdown()]).out,
        "# 3D"
    );
    let done = exchange(&["alpha", "3d", "guide", "--json"], None, vec![markdown()]);
    assert_eq!(
        done.out,
        "{\"content_type\":\"text/markdown\",\"text\":\"# 3D\"}\n"
    );
}

#[test]
fn an_empty_answer_is_a_success_and_says_so() {
    let done = exchange(
        &["keys", "delete", "abc", "--json"],
        None,
        vec![(
            request("DELETE", "/api/v1/keys/abc", &[], ""),
            reply(204, &[], ""),
        )],
    );
    assert_eq!(
        (done.status, done.out.as_str()),
        (0, "null\n"),
        "{}",
        done.err
    );
    assert!(done.err.contains("answered 204"), "{}", done.err);
}

#[test]
fn speed() {
    conformance::<OpenRouter>(component()).unwrap();
    let start = std::time::Instant::now();
    for _ in 0..10 {
        conformance::<OpenRouter>(component()).unwrap();
    }
    println!(
        "two command runs in the component: {:?}",
        start.elapsed() / 10
    );
    let start = std::time::Instant::now();
    for _ in 0..10 {
        get(&["keys", "get", "a"], "/api/v1/keys/a", json!({"data": {}}));
    }
    println!("one call: {:?}", start.elapsed() / 10);
}

#[test]
fn the_first_request_takes_only_one_page_selector() {
    for line in [
        &["files", "list", "--after", "f", "--cursor", "c", "--all"][..],
        &["files", "list", "--before-id", "f", "--param", "after_id=x"],
        &["files", "list", "--param", "offset=0", "--param", "after=f"],
        &["api", "GET", "/api/v1/files?cursor=c&after=f"],
        &[
            "api",
            "GET",
            "/api/v1/files?before_id=f",
            "--param",
            "offset=0",
        ],
    ] {
        assert!(wrong(line).contains("only one page selector"), "{line:?}");
    }
}

#[test]
fn only_a_paged_operation_takes_all() {
    for op in OPERATIONS.iter().filter(|op| op.turns.is_none()) {
        let line: Vec<_> = op.command.split(' ').chain(["--all"]).collect();
        let refusal = wrong(&line);
        assert!(
            refusal.contains("unexpected argument '--all'"),
            "{line:?}: {refusal}"
        );
    }
    assert!(wrong(&["api", "GET", "/api/v1/credits", "--all"]).contains("unknown flag --all"));
    assert_eq!(
        proposed(&["api", "GET", "/api/v1/keys", "--all"]),
        proposed(&["keys", "list", "--all"])
    );
}

#[test]
fn an_unreviewed_operation_is_a_write_even_if_labeled_read() {
    let mut op: Value = serde_json::from_str(
        include_str!("../api/operations.jsonl")
            .lines()
            .next()
            .unwrap(),
    )
    .unwrap();
    op["access"] = json!("read");
    op["key"] = json!("unknown");
    op["marks"] = json!(["unreviewed"]);
    assert!(
        serde_json::from_value::<Operation>(op.clone())
            .unwrap()
            .writes()
    );
    for field in ["method", "access", "key", "marks", "turns", "form"] {
        let mut bad = op.clone();
        bad[field] = if field == "marks" {
            json!(["unrecognized"])
        } else {
            json!("unrecognized")
        };
        let error = serde_json::from_value::<Operation>(bad).err().unwrap();
        assert!(
            error.to_string().contains("unrecognized"),
            "{field}: {error}"
        );
    }
}

#[test]
fn a_redirect_to_a_3d_file_explains_the_missing_signature() {
    let done = exchange(
        &["alpha", "3d", "content", "x"],
        None,
        vec![(
            request("GET", "/api/alpha/3d/x/content", &[], ""),
            reply(
                302,
                &[("location", "https://files.example.invalid/model?[redacted]")],
                "",
            ),
        )],
    );
    assert_eq!(done.status, 1);
    assert!(
        done.err.contains("https://files.example.invalid/model") && done.err.contains("signature"),
        "{}",
        done.err
    );
}

#[test]
fn a_literal_route_cannot_be_called_with_a_different_action() {
    for (method, path) in [
        ("DELETE", "/api/v1/files/usage"),
        ("PATCH", "/api/v1/routing/shadow-rules/targets"),
        ("DELETE", "/api/v1/routing/shadow-rules/targets"),
        ("PUT", "/api/v1/vault/interns/example/secrets/copy"),
    ] {
        assert_eq!(
            proposed(&["api", method, path]).0,
            "openrouter-admin.unlisted"
        );
    }
    assert!(wrong(&["files", "delete", "usage"]).contains("unlisted"));
    for (command, id, path, action) in [
        ("files get", "usage", "/api/v1/files/usage", "files.usage"),
        (
            "alpha 3d get",
            "setup",
            "/api/alpha/3d/setup",
            "alpha.3d.setup",
        ),
        (
            "videos get",
            "models",
            "/api/v1/videos/models",
            "videos.models.list",
        ),
    ] {
        let words: Vec<_> = command.split(' ').chain([id]).collect();
        assert!(wrong(&words).contains(&action.replace('.', " ")));
        assert_eq!(
            proposed(&["api", "GET", path]).0,
            format!("openrouter-admin.{action}")
        );
    }
}

#[test]
fn unlisted_calls_send_the_query_and_treat_uncertain_outcomes_as_writes() {
    let line = [
        "api",
        "GET",
        "/api/v1/new?q=%E9%9B%AA+test&extra=&extra=x%3Dy",
        "--header",
        "x-extra=1",
    ];
    let done = exchange(
        &line,
        None,
        vec![(
            request(
                "GET",
                "/api/v1/new?q=%E9%9B%AA+test&extra=&extra=x%3Dy",
                &[("x-extra", "1")],
                "",
            ),
            reply(502, &[JSON], r#"{"error":{"message":"No answer"}}"#),
        )],
    );
    assert_eq!(done.status, 5);
    assert!(done.err.contains("No answer") && done.err.contains("may have taken effect"));
}

#[test]
fn piped_json_keeps_utf8_and_fails_before_sending_invalid_input() {
    let line = ["keys", "update", "abc", "--body", "-"];
    let text = format!("{}雪", "a".repeat(8190));
    let input = format!("{{\r\n  \"name\": \"{text}\"\r\n}}");
    let done = exchange(
        &line,
        Some(input.as_bytes()),
        vec![(
            request(
                "PATCH",
                "/api/v1/keys/abc",
                &[JSON],
                &json!({"name":text}).to_string(),
            ),
            reply(200, &[JSON], "{}"),
        )],
    );
    assert_eq!(done.status, 0, "{}", done.err);
    for (bytes, cause) in [
        (&b"\xff"[..], "UTF-8"),
        (b"{", "EOF"),
        (
            br#"{"disabled":"no"}"#,
            "disabled in --body takes true or false",
        ),
    ] {
        let done = exchange(&line, Some(bytes), vec![]);
        assert_eq!(done.status, 2, "{}", done.err);
        assert!(done.err.contains(cause), "{}", done.err);
    }
}

#[test]
fn the_host_refuses_a_response_over_the_grant_limit() {
    use dekopon_broker_host::{BrokerHostError, HostCallRejection, PolicyViolation};
    let done = exchange(
        &["credits"],
        None,
        vec![(
            request("GET", "/api/v1/credits", &[], ""),
            reply(200, &[JSON], vec![b' '; 65537]),
        )],
    );
    done.unsaved();
    let failure = done.refusal.expect("host did not reject the response");
    let BrokerHostError::HostCallRejected {
        reason: HostCallRejection::Http(PolicyViolation::ByteLimit(Some(limit))),
        ..
    } = failure.as_ref()
    else {
        panic!("{failure:?}")
    };
    assert_eq!(limit.limit, 65536);
    assert_eq!(limit.key.as_str(), "maxResponseBytes");
}

impl Done {
    fn saved(&self, media: &str, body: &[u8]) -> Value {
        use std::os::unix::fs::FileExt;
        assert_eq!(self.status, 0, "{} {:?}", self.err, self.refusal);
        assert_eq!(self.assets.attached.len(), 1);
        assert_eq!(self.assets.files.len(), 1);
        let file = &self.assets.attached[0];
        assert_eq!(file.content_type, media);
        assert_eq!(file.bytes, body.len() as u64);
        assert_eq!(
            file.encoding,
            dekopon_broker_protocol::AssetEncoding::Identity
        );
        let mut bytes = vec![0; body.len()];
        self.assets.files[0]
            .file()
            .read_exact_at(&mut bytes, 0)
            .unwrap();
        assert_eq!(bytes, body);
        let receipt: Value = serde_json::from_str(&self.out).unwrap();
        assert_eq!(self.out, format!("{receipt}\n"));
        assert_eq!(receipt["bytes"], body.len());
        assert_eq!(receipt["content_type"], media);
        assert_eq!(receipt["saved"], true);
        receipt
    }

    fn unsaved(&self) {
        assert!(self.assets.attached.is_empty() && self.assets.files.is_empty());
        assert!(!self.out.contains("\"saved\":true"));
    }

    fn asset_refusal(&self) -> &dekopon_provider_sdk::asset::AssetError {
        use dekopon_broker_host::{BrokerHostError, HostCallRejection};
        self.unsaved();
        assert!(self.stdout.is_empty());
        let Some(BrokerHostError::HostCallRejected {
            reason: HostCallRejection::AssetCallRejected(error),
            ..
        }) = self.refusal.as_deref()
        else {
            panic!("{} {:?} {}", self.status, self.refusal, self.err)
        };
        error
    }
}

#[test]
fn chat_and_piped_uploads_share_the_multipart_form() {
    let audio = "audio transcriptions create --model m --keyterms one,two";
    let fields = [("keyterms[]","one"),("keyterms[]","two"),("model","m")]
        .map(|(name,text)| format!("--openrouter-part-0\r\ncontent-disposition: form-data; name=\"{name}\"\r\n\r\n{text}\r\n"))
        .concat();
    for (command, path, prefix) in [
        (
            "files create --workspace-id ws",
            "/api/v1/files?workspace_id=ws",
            "",
        ),
        (audio, "/api/v1/audio/transcriptions", fields.as_str()),
        (
            "api POST /api/v1/audio/transcriptions --body {\"keyterms\":[\"one\",\"two\"],\"model\":\"m\"}",
            "/api/v1/audio/transcriptions",
            fields.as_str(),
        ),
    ] {
        let bytes = b"\0\xffabc";
        for (flags, media, name) in [
            ("clip.wav", "application/octet-stream", "clip.wav"),
            ("chat-asset:3", "audio/wav", "chat-asset-3.wav"),
            ("chat-asset:3", "audio/mpeg", "chat-asset-3.mp3"),
            ("chat-asset:3", "audio/mp3", "chat-asset-3.mp3"),
            ("chat-asset:3", "audio/x-m4a", "chat-asset-3.m4a"),
            (
                "chat-asset:3 --file-name other.wav",
                "audio/wav",
                "other.wav",
            ),
        ] {
            let line = format!("{command} --file {flags}");
            let mut expected = request(
                "POST",
                path,
                &[(
                    "content-type",
                    "multipart/form-data; boundary=openrouter-part-0",
                )],
                "",
            );
            expected.body = format!("{prefix}--openrouter-part-0\r\ncontent-disposition: form-data; name=\"file\"; filename=\"{name}\"\r\ncontent-type: {media}\r\n\r\n").into_bytes();
            expected.body.extend(bytes);
            expected.body.extend(b"\r\n--openrouter-part-0--\r\n");
            let done = Fixture {
                piped: (flags == "clip.wav").then_some(bytes),
                chat: (flags != "clip.wav").then_some((media, bytes)),
                ..Default::default()
            }
            .run(
                &line.split_whitespace().collect::<Vec<_>>(),
                vec![(expected, reply(200, &[JSON], "{}"))],
            );
            assert_eq!(done.status, 0, "{} {:?}", done.err, done.refusal);
        }
        let line = format!("{command} --file chat-asset:3");
        let done = exchange(&line.split_whitespace().collect::<Vec<_>>(), None, vec![]);
        assert_eq!(
            done.asset_refusal().code,
            dekopon_provider_sdk::asset::AssetErrorCode::UnknownReference
        );
    }
    assert!(wrong(&["files", "create", "--file-name", "x"]).contains("needs --file"));
}

#[test]
fn saves_are_verbatim_and_pipes_keep_their_format() {
    let sample = b"{\"data\":[1]}";
    for (media, body, printed) in [
        (
            "application/json",
            sample.as_slice(),
            b"{\n  \"data\": [\n    1\n  ]\n}\n".as_slice(),
        ),
        ("text/plain", b"line\r\nlast", b"line\r\nlast"),
        ("text/plain; charset=utf-8", b"line", b"line"),
        ("audio/mpeg", b"\0\xffabc", b"\0\xffabc"),
    ] {
        let fetch = |flag: &[&str]| {
            exchange(
                &[&["files", "content", "f"][..], flag].concat(),
                None,
                vec![(
                    request("GET", "/api/v1/files/f/content", &[], ""),
                    reply(200, &[("content-type", media)], body),
                )],
            )
        };
        fetch(&["--save"]).saved(media, body);
        let pipe = fetch(&[]);
        assert_eq!(pipe.status, 0);
        pipe.unsaved();
        assert_eq!(pipe.stdout, printed);
        if media == "audio/mpeg" {
            fetch(&["--json"]).saved(media, body);
        }
    }
    for line in [
        "keys list --save --all",
        "api GET /api/v1/keys --all --save",
    ] {
        assert!(
            wrong(&line.split_whitespace().collect::<Vec<_>>()).contains("--save takes one reply")
        );
    }
    let body =
        json!({"data":[1],"total_count":2,"meta":{"warnings":["try again"],"truncated":true}});
    let done = get(&["keys", "list", "--save"], "/api/v1/keys", body.clone());
    done.saved(JSON.1, body.to_string().as_bytes());
    assert!(!done.err.contains("--all"), "{}", done.err);
    for note in ["1 of 2", "--offset 1", "try again", "cut this short"] {
        assert!(done.err.contains(note), "{}", done.err);
    }
    for error in [
        json!({"error":{"message":"unavailable"}}),
        json!({"type":"error","message":"unavailable"}),
        json!({"choices":[{"message":{"content":"partial"},"error":{"message":"unavailable"}}]}),
    ] {
        let done = get(&["credits", "--save"], "/api/v1/credits", error);
        assert_eq!(done.status, 1);
        assert!(done.err.contains("unavailable"), "{}", done.err);
        done.unsaved();
    }
}

#[test]
fn downloaded_files_are_data_even_when_they_look_like_service_errors() {
    for (command, path) in [
        ("files content f", "/api/v1/files/f/content"),
        (
            "api GET /api/v1/containers/c/files/f/content",
            "/api/v1/containers/c/files/f/content",
        ),
    ] {
        for (header, bytes) in [
            (JSON, r#"{"error":"my notes"}"#),
            (SSE, "data: partial\n\n"),
        ] {
            for flag in ["--save", "--json", ""] {
                let line = format!("{command} {flag}");
                let done = exchange(
                    &line.split_whitespace().collect::<Vec<_>>(),
                    None,
                    vec![(request("GET", path, &[], ""), reply(200, &[header], bytes))],
                );
                assert_eq!(done.status, 0, "{}", done.err);
                if flag == "--save" {
                    done.saved(header.1, bytes.as_bytes());
                } else {
                    assert!(done.out.contains(if header == JSON {
                        "my notes"
                    } else {
                        "partial"
                    }));
                    done.unsaved();
                }
            }
        }
    }
}

#[test]
fn file_limit_applies_across_pieces_below_the_http_limit() {
    const LIMIT: usize = 20000;
    let bytes = vec![0xfb; LIMIT + 1];
    for flag in ["--save", "--json"] {
        let fetch = |body: &[u8]| {
            Fixture {
                limit: Some(LIMIT as u64),
                ..Default::default()
            }
            .run(
                &["api", "GET", "/api/v1/files/f/content", flag],
                vec![(
                    request("GET", "/api/v1/files/f/content", &[], ""),
                    reply(200, &[("content-type", "audio/mpeg")], body),
                )],
            )
        };
        fetch(&bytes[..LIMIT]).saved("audio/mpeg", &bytes[..LIMIT]);
        let over = fetch(&bytes);
        let error = over.asset_refusal();
        assert_eq!(
            error.code,
            dekopon_provider_sdk::asset::AssetErrorCode::TooLarge
        );
        assert!(
            error
                .message
                .contains("20001 bytes, over the 20000 byte limit"),
            "{error}"
        );
    }
}

const SSE: (&str, &str) = ("content-type", "text/event-stream");
const CHAT: &[&str] = &[
    "chat",
    "completions",
    "create",
    "--model",
    "m",
    "--messages",
    "[]",
    "--stream",
    "true",
];
fn chat() -> Request {
    request(
        "POST",
        "/api/v1/chat/completions",
        &[JSON],
        r#"{"messages":[],"model":"m","stream":true}"#,
    )
}

#[test]
fn chat_events_need_done_and_save_the_exact_wire_body() {
    // Split the first data field across two reads of the response handle.
    let partial = format!(
        ": {}\r\n\r\ndata: {{\"choices\":[{{\"delta\":{{\"content\":\"partial\"}}}}]}}\r\n\r\n",
        "x".repeat(16360)
    );
    for (ending, why) in [
        ("data: [DONE]\n\n", ""),
        (
            "data: {\"error\":{\"message\":\"stream broke\"}}\n\n",
            "stream broke",
        ),
        ("", "Missing completion marker [DONE]"),
    ] {
        let body = format!("{partial}{ending}");
        for flags in [&[][..], &["--save"][..], &["--json"][..]] {
            let done = exchange(
                &[CHAT, flags].concat(),
                None,
                vec![(chat(), reply(200, &[SSE], body.as_bytes()))],
            );
            if flags.is_empty() {
                assert_eq!(done.out, body);
            } else if flags == ["--json"] {
                assert_eq!(done.out.lines().count(), 1);
                let result: Value = serde_json::from_str(&done.out).unwrap();
                assert_eq!(
                    result["events"][0]["choices"][0]["delta"]["content"],
                    "partial"
                );
            }
            if why.is_empty() {
                assert_eq!(done.status, 0, "{}", done.err);
                if flags == ["--save"] {
                    done.saved(SSE.1, body.as_bytes());
                }
            } else {
                assert_eq!(done.status, 1, "{}", done.err);
                assert!(done.err.contains(why), "{}", done.err);
                assert_eq!(done.err.contains("Missing completion"), ending.is_empty());
                done.unsaved();
            }
        }
    }
}

#[test]
fn speech_joins_independently_padded_deltas_only_on_done() {
    let line = &[
        "audio",
        "speech",
        "create",
        "--input",
        "hi",
        "--model",
        "m",
        "--stream-format",
        "sse",
        "--timestamp-granularities",
        "word",
    ];
    let timing =
        json!({"type":"speech.timestamps.delta","words":[{"text":"hi","start":0,"end":1}]});
    let partial = format!(
        ": {}\n\ndata: {{\"type\":\"speech.audio.delta\",\"audio\":\"YQ==\"}}\n\ndata: {timing}\n\ndata: {{\"type\":\"speech.audio.delta\",\"audio\":\"YmM=\"}}\n\n",
        "a".repeat(16360)
    );
    let fetch = |flags: &[&str], body: &str| {
        exchange(
            &[&line[..], flags].concat(),
            None,
            vec![(
                request(
                    "POST",
                    "/api/v1/audio/speech",
                    &[JSON],
                    r#"{"input":"hi","model":"m","stream_format":"sse","timestamp_granularities":["word"]}"#,
                ),
                reply(
                    200,
                    &[SSE, ("X-Audio-Media-Type", "audio/wav")],
                    body.as_bytes(),
                ),
            )],
        )
    };
    for (ending, why) in [
        ("data: {\"type\":\"speech.audio.done\"}\n\n", ""),
        (
            "event: error\ndata: {\"message\":\"no more speech\"}\n\n",
            "no more speech",
        ),
        (
            "data: [DONE]\n\n",
            "Missing completion marker speech.audio.done",
        ),
        (
            "data: {\"type\":\"speech.audio.delta\",\"audio\":\"!\"}\n\n",
            "Invalid speech.audio.delta",
        ),
        (
            "data: {\"type\":\"speech.audio.delta\",\n\ndata: {\"type\":\"speech.audio.done\"}\n\n",
            "Invalid speech event",
        ),
    ] {
        let body = format!("{partial}{ending}");
        for flags in [&[][..], &["--save"][..], &["--json"][..]] {
            let done = fetch(flags, &body);
            if flags.is_empty() {
                assert!(done.out.contains(&timing.to_string()), "{}", done.err);
            }
            if why.is_empty() {
                if flags.is_empty() {
                    assert_eq!(done.status, 0);
                    assert_eq!(done.assets.attached.len(), 1);
                } else {
                    let result = done.saved("audio/wav", b"abc");
                    assert_eq!(result["timings"], json!([timing]));
                }
            } else {
                assert_eq!(done.status, 1);
                assert!(done.err.contains(why), "{}", done.err);
                assert_eq!(
                    done.err.contains("Missing completion"),
                    ending.contains("[DONE]")
                );
                done.unsaved();
            }
        }
    }
}

#[test]
fn lost_transport_keeps_a_write_uncertain() {
    let done = exchange(
        CHAT,
        None,
        vec![(
            chat(),
            reply(200, &[SSE, ("content-length", "500")], "data: partial\n\n"),
        )],
    );
    assert_eq!(done.status, 5, "{} {:?}", done.err, done.refusal);
    assert!(done.err.contains("may have taken effect"));
    done.unsaved();
}

#[test]
fn each_stream_needs_its_own_marker() {
    for (path, body, marker) in [
        ("messages", r#"{"messages":[],"model":"m"}"#, "message_stop"),
        ("images", r#"{"model":"m"}"#, "image_generation.completed"),
        ("responses", r#"{"model":"m"}"#, "response.completed"),
    ] {
        let path = format!("/api/v1/{path}");
        let fetch = |data: &str| {
            exchange(
                &["api", "POST", &path, "--body", body, "--save"],
                None,
                vec![(
                    request("POST", &path, &[JSON], body),
                    reply(200, &[SSE], data.as_bytes()),
                )],
            )
        };
        let good = format!("event: {marker}\ndata: {{\"type\":\"{marker}\"}}\n\n");
        fetch(&good).saved(SSE.1, good.as_bytes());
        if marker == "response.completed" {
            let capped = "event: response.incomplete\ndata: {\"response\":{\"status\":\"incomplete\",\"incomplete_details\":null}}\n\n";
            fetch(capped).saved(SSE.1, capped.as_bytes());
        }
        let bad = fetch("data: [DONE]\n\n");
        assert_eq!(bad.status, 1);
        assert!(bad.err.contains(marker));
        bad.unsaved();
    }
}

#[test]
fn responses_report_why_generation_stopped_and_keep_the_terminal_event() {
    let path = "/api/v1/responses";
    let body = r#"{"input":"hi","max_output_tokens":16,"model":"m","stream":true}"#;
    let delta = "data: {\"type\":\"response.output_text.delta\",\"delta\":\"partial\"}\n\n";
    let capped = json!({"type":"response.incomplete","response":{
        "status":"incomplete","error":null,"incomplete_details":{"reason":"max_output_tokens"}
    }});
    let stream = format!("{delta}data: {capped}\n\ndata: [DONE]\n\n");
    for (command, uri) in [
        (
            "responses create --model m --input hi --max-output-tokens 16 --stream true".to_owned(),
            path,
        ),
        (format!("api POST {path} --body {body}"), path),
        (
            format!("presets create-from-responses demo --body {body}"),
            "/api/v1/presets/demo/responses",
        ),
    ] {
        for flag in ["", "--json", "--save"] {
            let line = format!("{command} {flag}");
            let fetch = |data: &str| {
                exchange(
                    &line.split_whitespace().collect::<Vec<_>>(),
                    None,
                    vec![(
                        request("POST", uri, &[JSON], body),
                        reply(200, &[SSE], data.as_bytes()),
                    )],
                )
            };
            let done = fetch(&stream);
            assert!(done.err.contains("max_output_tokens"), "{}", done.err);
            assert!(!done.err.contains("Missing completion"));
            assert_eq!(done.status, 0, "{}", done.err);
            match flag {
                "--save" => {
                    done.saved(SSE.1, stream.as_bytes());
                }
                "--json" => {
                    assert_eq!(done.out.lines().count(), 1);
                    let result: Value = serde_json::from_str(&done.out).unwrap();
                    assert_eq!(result["events"][1], capped);
                }
                _ => assert_eq!(done.out, stream),
            }
            for (ending, reason) in [
                ("", "Missing completion marker response.completed"),
                (
                    r#"data: {"type":"response.failed","response":{"error":{"message":"provider disconnected"}}}"#,
                    "provider disconnected",
                ),
                (
                    r#"data: {"type":"response.incomplete","response":{"error":{"message":"upstream error"}}}"#,
                    "upstream error",
                ),
            ] {
                let failed = fetch(&format!("{delta}{ending}"));
                assert_eq!(failed.status, 1);
                assert!(failed.err.contains(reason), "{}", failed.err);
                assert_eq!(failed.err.contains("Missing completion"), ending.is_empty());
                assert_eq!(failed.out.contains("partial"), flag != "--save");
                failed.unsaved();
            }
        }
    }
}

#[test]
fn speech_errors_survive_a_missing_media_header() {
    let path = "/api/v1/audio/speech";
    let body = r#"{"input":"hi","model":"m","stream_format":"sse"}"#;
    for (event, reason) in [
        (r#"{"type":"error","message":"no capacity"}"#, "no capacity"),
        (r#"{"type":"speech.audio.done"}"#, "X-Audio-Media-Type"),
    ] {
        let done = exchange(
            &["api", "POST", path, "--body", body, "--json"],
            None,
            vec![(
                request("POST", path, &[JSON], body),
                reply(200, &[SSE], format!("data: {event}\n\n")),
            )],
        );
        assert_eq!(done.status, 1);
        assert!(done.err.contains(reason), "{}", done.err);
        done.unsaved();
    }
}

#[test]
fn a_multipart_boundary_can_cross_two_chat_reads() {
    let bytes = format!("{}openrouter-part-0", "x".repeat(16380));
    let body = format!(
        "--openrouter-part-1\r\ncontent-disposition: form-data; name=\"file\"; filename=\"chat-asset-3.txt\"\r\ncontent-type: text/plain\r\n\r\n{bytes}\r\n--openrouter-part-1--\r\n"
    );
    let done = Fixture {
        chat: Some(("text/plain", bytes.as_bytes())),
        ..Default::default()
    }
    .run(
        &["api", "POST", "/api/v1/files", "--file", "chat-asset:3"],
        vec![(
            request(
                "POST",
                "/api/v1/files",
                &[(
                    "content-type",
                    "multipart/form-data; boundary=openrouter-part-1",
                )],
                &body,
            ),
            reply(200, &[JSON], "{}"),
        )],
    );
    assert_eq!(done.status, 0, "{}", done.err);
}
