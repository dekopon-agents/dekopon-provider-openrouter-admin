use crate::show::plain;
use crate::table::{Argument, Form, Key, Kind, Mark, Method, OPERATIONS, Operation, Place};
use clap::{Arg, ArgAction, ArgMatches, Command};
use std::collections::BTreeMap;
use std::sync::LazyLock;

#[derive(Default)]
struct Group {
    leaf: Option<usize>,
    alias: bool,
    inside: BTreeMap<&'static str, Group>,
}

static GROUPS: LazyLock<Group> = LazyLock::new(|| {
    let mut top = Group::default();
    for (index, operation) in OPERATIONS.iter().enumerate() {
        place(&mut top, &operation.command, index, false);
    }
    for (index, operation) in OPERATIONS.iter().enumerate() {
        for other in &operation.also {
            place(&mut top, other, index, true);
        }
    }
    top.inside.values_mut().for_each(alone);
    top
});

fn place(top: &mut Group, words: &'static str, index: usize, alias: bool) {
    let mut at = top;
    for word in words.split(' ') {
        at = at.inside.entry(word).or_insert_with(|| Group {
            alias,
            ..Group::default()
        });
    }
    at.leaf = Some(index);
}

fn alone(group: &mut Group) {
    group.inside.values_mut().for_each(alone);
    if group.leaf.is_none() && group.inside.len() == 1 {
        group.leaf = group.inside.values().next().and_then(|only| only.leaf);
    }
}

pub fn command() -> Command {
    let command = Command::new("openrouter")
        .about("Every operation of the OpenRouter API")
        .version(env!("CARGO_PKG_VERSION"))
        .subcommand_required(true)
        .arg_required_else_help(true)
        .disable_help_subcommand(true)
        .override_help(TOP);
    GROUPS
        .inside
        .iter()
        .map(|(word, group)| build(word, group))
        .fold(command, Command::subcommand)
        .subcommand(
            shared(Command::new("api"))
                .about("Any path at all: api GET /api/v1/keys")
                .arg(
                    Arg::new("method")
                        .required(true)
                        .value_parser(clap::value_parser!(Method)),
                )
                .arg(Arg::new("path").required(true))
                .arg(
                    Arg::new("+file")
                        .long("file")
                        .value_name("NAME|chat-asset:N")
                        .help(FILE),
                )
                .arg(file_name())
                .arg(all()),
        )
}

fn build(word: &'static str, group: &'static Group) -> Command {
    let mut command = Command::new(word)
        .disable_help_subcommand(true)
        .hide(group.alias);
    command = match group.leaf {
        Some(index) => leaf(command, index),
        None => command
            .about(below(group).join(", "))
            .subcommand_required(true)
            .arg_required_else_help(true),
    };
    if group.leaf.is_some() && !group.inside.is_empty() {
        command = command
            .args_conflicts_with_subcommands(true)
            .subcommand_negates_reqs(true);
    }
    group
        .inside
        .iter()
        .map(|(word, inside)| build(word, inside))
        .fold(command, Command::subcommand)
}

fn below(group: &'static Group) -> Vec<String> {
    let mut all = Vec::new();
    for (word, inside) in group.inside.iter().filter(|(_, inside)| !inside.alias) {
        if inside.inside.is_empty() {
            let writes = inside.leaf.is_some_and(|index| OPERATIONS[index].writes());
            all.push(format!("{word}{}", if writes { " [write]" } else { "" }));
        }
        all.extend(below(inside).iter().map(|rest| format!("{word} {rest}")));
    }
    all
}

const FILE: &str = "Use an unquoted chat-asset:3, or give a name and pipe the bytes in.";

fn file_name() -> Arg {
    Arg::new("+file-name")
        .long("file-name")
        .value_name("NAME")
        .help("Override the upload name, e.g. --file chat-asset:3 --file-name sample.wav")
}

fn shared(command: Command) -> Command {
    let pair = |id, name, help| {
        Arg::new(id)
            .long(name)
            .value_name("NAME=VALUE")
            .action(ArgAction::Append)
            .help(help)
    };
    command
        .arg(
            Arg::new("+json")
                .long("json")
                .action(ArgAction::SetTrue)
                .help("One JSON value on one line, whatever the answer is"),
        )
        .arg(Arg::new("+save").long("save").action(ArgAction::SetTrue)
            .help("Attach the exact reply to this chat within its file limit and print a JSON receipt. Omit --all."))
        .arg(pair("+param", "param", "A query value with no flag here"))
        .arg(pair("+header", "header", "A header with no flag here"))
        .arg(
            Arg::new("+body")
                .long("body")
                .value_name("JSON")
                .help("The whole body; flags are laid over it. - reads stdin"),
        )
        .args(CREDIT.map(|name| Arg::new(name).long(name).value_name("TEXT").hide(true)))
}

pub const CREDIT: [&str; 4] = [
    "http-referer",
    "x-openrouter-title",
    "x-openrouter-categories",
    "x-openrouter-app-visibility",
];

fn all() -> Arg {
    Arg::new("+all")
        .long("all")
        .action(ArgAction::SetTrue)
        .help(format!(
            "Every page of a paged list, up to {}",
            crate::PAGES
        ))
}

fn leaf(command: Command, index: usize) -> Command {
    let operation: &'static Operation = &OPERATIONS[index];
    let about = if operation.writes() {
        format!("[write] {}", operation.about)
    } else if operation.path == crate::spend::QUERY {
        format!(
            "{}\nFor spend by user, api_key_id or model without --granularity, we round --time-range out to whole UTC days. A UTC midnight end is exclusive. For seven days including today, start at 00:00 UTC six days ago and end now.",
            operation.about
        )
    } else {
        operation.about.clone()
    };
    let mut command = shared(command.about(about)).after_help(after(operation));
    if operation.method == Method::Get {
        command = command.mut_arg("+body", |arg| arg.hide(true));
    }
    if operation.turns.is_some() {
        command = command.arg(all());
    }
    if operation
        .args
        .iter()
        .any(|argument| !argument.whole.is_empty() || argument.choices.len() > MANY)
    {
        command = command.arg(
            Arg::new("+shape")
                .long("shape")
                .value_name("FLAG")
                .help("Print all that one flag takes; this page shortens it"),
        );
    }
    let mut usage = format!("openrouter {}", operation.command);
    for argument in &operation.args {
        if argument.place == Place::Path {
            usage += &format!(" {}", argument.name.to_uppercase());
        }
        if argument.kind == Kind::File {
            command = command.arg(file_name());
        }
        command = command.arg(arg(argument));
    }
    if let Some(argument) = in_place(operation) {
        usage += &format!(" {}", argument.name.to_uppercase());
        command = command.arg(
            Arg::new("+in-place")
                .value_name(argument.name.to_uppercase())
                .help(format!("The same as --{}", argument.flag)),
        );
    }
    command.override_usage(usage + " [flags]")
}

pub fn in_place(operation: &'static Operation) -> Option<&'static Argument> {
    let mut needed = operation.args.iter().filter(|argument| argument.required);
    let only = needed.next()?;
    (needed.next().is_none() && only.place == Place::Query).then_some(only)
}

fn arg(argument: &'static Argument) -> Arg {
    let arg = Arg::new(argument.name.as_str());
    // What's required is checked in one place, for commands, --body and api alike.
    if argument.place == Place::Path {
        return arg
            .value_name(argument.name.to_uppercase())
            .help(argument.about.as_str());
    }
    let mut value = match argument.kind {
        Kind::String => "TEXT",
        Kind::Integer | Kind::Number => "N",
        Kind::Boolean => "true|false",
        Kind::Strings => "A,B",
        Kind::Json => "JSON",
        Kind::TextOrJson => "TEXT|JSON",
        Kind::File => "NAME|chat-asset:N",
    }
    .to_owned();
    if argument.null {
        value += "|null";
    }
    let mut help = Vec::new();
    if argument.required {
        help.push("[required]".to_owned());
    }
    if argument.kind == Kind::File {
        help.push(FILE.to_owned());
    }
    help.push(argument.about.clone());
    if !argument.choices.is_empty() {
        help.push(format!("One of: {}", options(argument)));
    }
    help.push(argument.shape.clone());
    if !argument.whole.is_empty() {
        help.push(format!("(--shape {} for all of it)", argument.flag));
    }
    help.retain(|part| !part.is_empty());
    let arg = arg
        .long(argument.flag.as_str())
        .value_name(value)
        .help(help.join(" "))
        .allow_negative_numbers(argument.kind != Kind::Boolean);
    match argument.kind {
        Kind::Strings => arg.action(ArgAction::Append),
        Kind::Boolean => arg.num_args(0..=1).default_missing_value("true"),
        Kind::String
        | Kind::Integer
        | Kind::Number
        | Kind::Json
        | Kind::TextOrJson
        | Kind::File => arg,
    }
}

const MANY: usize = 30;

pub fn every(argument: &Argument) -> String {
    joined(&argument.choices)
}

pub fn options(argument: &Argument) -> String {
    let all = &argument.choices;
    if all.len() <= MANY {
        return joined(all);
    }
    let (some, count, flag) = (joined(&all[..5]), all.len(), &argument.flag);
    format!("{some}, … ({count} in all: --shape {flag})")
}

fn joined(all: &[serde_json::Value]) -> String {
    all.iter().map(plain).collect::<Vec<_>>().join(", ")
}

fn after(operation: &Operation) -> String {
    let mut after = format!("{} {}\n", operation.method.as_str(), operation.path);
    let login = match operation.key {
        Key::Ordinary => "ordinary key",
        Key::Management => "management key",
        Key::Either => "ordinary or management key",
        Key::Browser => "signed-in browser only",
        Key::None => "none",
        Key::Unknown => "unknown",
    };
    after += &format!("Login: {login}\n");
    if !operation.answers.is_empty() {
        after += &format!("Returns: {}\n", operation.answers.join(", "));
    }
    if !operation.fields.is_empty() {
        let label = match operation.form {
            Form::List => "Item fields",
            Form::Data => "Data fields",
            Form::Object | Form::Other => "Answers with",
        };
        after += &format!("{label}: {}\n", operation.fields.join(", "));
    }
    if operation.path == crate::events::SPEECH {
        after += "--stream-format sse attaches one complete recording. Add --timestamp-granularities word to print timings. --json or --save includes them in the receipt.\n";
    }
    if !operation.note.is_empty() {
        after += &format!("{}\n", operation.note);
    }
    for (mark, line) in [
        (Mark::Money, "This spends money.\n"),
        (
            Mark::TestRequest,
            "This can send a test request to your endpoint.\n",
        ),
        (Mark::People, "The answer can include personal data.\n"),
        (Mark::Unreviewed, "Unreviewed operations count as writes.\n"),
        (
            Mark::OpenLink,
            "The answer has a link that opens without a key.\n",
        ),
        (
            Mark::Text,
            "The answer can hold what people wrote. Quote no more than you were asked for.\n",
        ),
        (
            Mark::Retired,
            "OpenRouter has retired this; it always answers 410.\n",
        ),
    ] {
        if operation.marks.contains(&mark) {
            after += line;
        }
    }
    for (places, line) in [
        (
            operation.takes_secrets().collect::<Vec<_>>(),
            "Takes a secret in",
        ),
        (
            operation.gives_secrets().collect(),
            "Answers with a new secret in",
        ),
    ] {
        if !places.is_empty() {
            after += &format!("{line} {}. It stays in this chat.\n", places.join(", "));
        }
    }
    after
}

pub fn chosen(matches: &ArgMatches) -> (Option<usize>, &ArgMatches) {
    let (mut group, mut at) = (Some(&*GROUPS), matches);
    while let Some((word, inside)) = at.subcommand() {
        group = group.and_then(|group| group.inside.get(word));
        at = inside;
    }
    (group.and_then(|group| group.leaf), at)
}

const TOP: &str = "\
Every operation of the OpenRouter API.

  openrouter credits                       dollars left (total_credits - total_usage)
  openrouter keys list --all               one workspace's keys and their limits
  openrouter workspaces list               the ids that --workspace-id takes
  openrouter usage --help                  who or what spent most, today or any day
  openrouter models prices AUTHOR/SLUG     each provider's price for a model
  openrouter generation ID                 what one request cost
  openrouter endpoints zdr --save          attach one reply within the file limit (omit --all)
  openrouter files create --file chat-asset:3  [write] upload file 3, or pipe bytes with --file NAME
  openrouter GROUP [VERB] --help           a group's commands or a command's flags
  openrouter api GET /api/v1/keys          any path, by hand

Account: activity analytics api-key-tags byok credits external-users generation guardrails key keys
  observability organization presets private-endpoints private-providers routing scim skills workspaces
Catalogue: benchmarks classifications datasets endpoints models providers tools
Work: alpha audio batches chat completions containers decisions embeddings feedback files images
  messages rerank responses systemone vault videos
Sign-in: auth oauth

Commands marked [write] can change the account or spend credit.
Unlisted api calls count as writes. Arguments and answers, including secrets, stay in the chat.
Money is in US dollars. Model prices are per token. Days are UTC.
Many lists cover one workspace and one page. Read what's printed after them.
Pipe full replies. --json prints one line, saving binary replies to chat.
Flags are OpenRouter's own names, with - for _. A list is a,b or [\"a\",\"b\"].
For text starting with a dash, use = as in --name=--help.
Exit 2 means invalid input. Nothing was sent. Exit 1 means refusal. For 75, wait.
On exit 5 the request may have taken effect. Check before sending it again.
";
