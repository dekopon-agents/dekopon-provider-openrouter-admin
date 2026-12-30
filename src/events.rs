use crate::{
    Call,
    fail::{self, Failed},
    files::{self, Attachment, PIECE, Reader},
    table::Operation,
};
use base64::{Engine, engine::general_purpose::STANDARD};
use dekopon_provider_sdk::provider::{Assets, Stdout, StreamedResponse};
use serde_json::Value;
use std::io::{BufRead, BufReader, Write};

pub const SPEECH: &str = "/api/v1/audio/speech";
const INCOMPLETE: &str = "response.incomplete";

enum Stream {
    Chat,
    Messages,
    Responses,
    Images,
    Speech,
}

impl Stream {
    fn markers(&self) -> &'static [&'static str] {
        match self {
            Self::Chat => &["[DONE]"],
            Self::Messages => &["message_stop"],
            Self::Responses => &["response.completed", INCOMPLETE],
            Self::Images => &["image_generation.completed"],
            Self::Speech => &["speech.audio.done"],
        }
    }
}

enum Output<'a> {
    Print,
    Json {
        first: bool,
    },
    Save,
    Speech {
        audio: Option<Attachment<'a>>,
        timings: Option<Vec<Value>>,
    },
}

pub fn receive(
    operation: Option<&Operation>,
    call: &Call,
    response: &StreamedResponse,
    assets: &Assets,
    out: &mut Stdout,
) -> Result<(), Failed> {
    let stream = match operation.map(|op| op.path.as_str()) {
        Some(SPEECH) => Stream::Speech,
        Some(path) if path.ends_with("/messages") => Stream::Messages,
        Some(path) if path.ends_with("/responses") => Stream::Responses,
        Some("/api/v1/images" | "/api/v1/images/generations") => Stream::Images,
        _ => Stream::Chat,
    };
    let mut output = match stream {
        Stream::Speech => {
            let media = crate::header(response, "x-audio-media-type")?;
            // Even a stream without an audio header can explain a service failure.
            Output::Speech {
                audio: if media.is_empty() {
                    None
                } else {
                    Some(Attachment::new(assets, media)?)
                },
                timings: (call.save || call.json).then(Vec::new),
            }
        }
        _ if call.save => Output::Save,
        _ if call.json => {
            write!(out, "{{\"content_type\":\"text/event-stream\",\"events\":[")?;
            Output::Json { first: true }
        }
        _ => Output::Print,
    };
    let result = read_events(
        BufReader::with_capacity(PIECE, Reader::new(&response.body)),
        &stream,
        operation.is_none_or(Operation::writes),
        &mut output,
        out,
    );
    if matches!(output, Output::Json { .. }) {
        writeln!(out, "]}}")?;
    }
    result?;
    match output {
        Output::Print | Output::Json { .. } => Ok(()),
        Output::Save => files::save(
            &response.body,
            crate::header(response, "content-type")?,
            assets,
            out,
        ),
        Output::Speech { audio: None, .. } => Err(Failed::answer(
            "Speech stream lacks X-Audio-Media-Type. Check the response headers.",
        )),
        Output::Speech {
            audio: Some(file),
            timings: None,
        } => file.attach(),
        Output::Speech {
            audio: Some(file),
            timings,
        } => file.finish(out, timings),
    }
}

fn read_events(
    mut reader: impl BufRead,
    stream: &Stream,
    writes: bool,
    output: &mut Output<'_>,
    out: &mut impl Write,
) -> Result<(), Failed> {
    let mut line = String::new();
    let mut named = String::new();
    let mut data = String::new();
    let mut complete = false;
    loop {
        line.clear();
        let end = reader.read_line(&mut line)? == 0;
        if matches!(output, Output::Print) {
            out.write_all(line.as_bytes())?;
        }
        let line = line.trim_end_matches(['\r', '\n']);
        if !line.is_empty() {
            if let Some(value) = line.strip_prefix("data:") {
                if !data.is_empty() {
                    data.push('\n');
                }
                data.push_str(value.strip_prefix(' ').unwrap_or(value));
            } else if let Some(value) = line.strip_prefix("event:") {
                named = value.trim().to_owned();
            }
            continue;
        }
        let payload = data.trim();
        if payload == "[DONE]" {
            complete |= matches!(stream, Stream::Chat);
        } else if !payload.is_empty() || !named.is_empty() {
            let event: Value = match serde_json::from_str(payload) {
                Ok(event) => event,
                Err(error) if matches!(stream, Stream::Speech) && named != "error" => {
                    return Err(Failed::answer(&format!(
                        "Invalid speech event: {error}. Check before repeating a paid request."
                    )));
                }
                // Other streams and named errors can carry plain text.
                Err(_) => Value::from(payload),
            };
            let kind = event["type"].as_str().unwrap_or(&named);
            if let Output::Json { first } = output {
                if !*first {
                    write!(out, ",")?;
                }
                write!(out, "{event}")?;
                *first = false;
            }
            if let Some(error) = fail::service_error(&event, writes) {
                return Err(error);
            }
            if named == "error" {
                return Err(fail::event_error(&event, writes));
            }
            if matches!(stream, Stream::Responses) && kind == INCOMPLETE {
                let response = &event["response"];
                if !response["error"].is_null() {
                    return Err(fail::event_error(&response["error"], writes));
                }
                let reason = response["incomplete_details"]["reason"]
                    .as_str()
                    .unwrap_or("no reason given");
                crate::tell(&format!(
                    "OpenRouter stopped generation early ({reason}). The answer is partial."
                ));
            }
            complete |= !matches!(stream, Stream::Chat) && stream.markers().contains(&kind);
            if let Output::Speech { audio, timings } = output {
                match kind {
                    "speech.audio.delta" if !complete => {
                        let encoded = event["audio"].as_str().ok_or_else(|| {
                            Failed::answer("Missing audio in speech.audio.delta. Check the stream.")
                        })?;
                        let bytes = STANDARD.decode(encoded).map_err(|error| {
                            Failed::answer(&format!("Invalid speech.audio.delta audio: {error}"))
                        })?;
                        if let Some(file) = audio {
                            file.append(&bytes)?;
                        }
                    }
                    "speech.timestamps.delta" => match timings {
                        Some(timings) => timings.push(event),
                        None => writeln!(out, "{event}")?,
                    },
                    _ => {}
                }
            }
        }
        if end {
            break;
        }
        named.clear();
        data.clear();
    }
    if !complete {
        return Err(Failed::answer(&format!(
            "Missing completion marker {}. The stream is incomplete. Check before repeating a paid request.",
            stream.markers().join(" or ")
        )));
    }
    Ok(())
}
