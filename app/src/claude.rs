//! The messages that Claude Code exchanges in its "stream-json" mode.

use serde::Serialize;
use serde_json::{Value, json};
use std::path::Path;

pub const ARGUMENTS: &[&str] = &[
    "claude",
    "--print",
    "--verbose",
    "--input-format=stream-json",
    "--output-format=stream-json",
    "--include-partial-messages",
    "--permission-prompt-tool=stdio",
    // Opens a model in the viewer, see below.
    "--allowed-tools=Bash(touch models/*)",
    "--append-system-prompt",
    "You are running inside the CAD chat app. The user sees the 3D viewer next to this chat and may not \
     be a programmer. The viewer and watch.py are already running: a model is built and shown when you \
     save it. Don't start them yourself. Messages start with a <cad-chat> block that the app adds: it says \
     which model is open and may name a picture of the user's current 3D view. \"This\" or \"it\" usually \
     means that model. Read the picture when the question is about what the user sees. To open another \
     model in the viewer, run: touch models/<name>.py",
];

#[derive(Debug, PartialEq)]
pub enum Event {
    /// The conversation has this id; it can be resumed with it.
    Session(String),
    /// A new piece of text begins.
    TextStarted,
    /// More text for the current piece.
    TextAdded(String),
    /// The whole text of the current piece.
    Text(String),
    /// Claude uses a tool, described for the user.
    Tool(String),
    /// Claude waits for permission or an answer.
    Request(Request),
    /// A request no longer needs an answer.
    Cancelled(String),
    /// A request that this app doesn't know.
    Unsupported(String),
    /// The models to choose from
    Models(Vec<Model>),
    /// Claude Code can't use the chosen model, and why
    ModelRefused(String),
    /// Claude has finished its turn, perhaps with an error.
    Done(Option<String>),
}

#[derive(Debug, PartialEq, Clone, Serialize)]
pub struct Model {
    pub value: String,
    pub name: String,
    pub description: String,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Request {
    pub id: String,
    pub tool: String,
    pub input: Value,
    /// Rules that Claude Code suggests to avoid asking again.
    pub suggestions: Value,
}

fn text(value: &Value, key: &str) -> String {
    value[key].as_str().unwrap_or_default().to_owned()
}

/// What a line of output means. `None` if it isn't a message at all.
pub fn parse(line: &str, project: &Path) -> Option<Vec<Event>> {
    let message: Value = serde_json::from_str(line).ok()?;
    let kind = message["type"].as_str()?;
    // Subagents report to Claude, not to the user.
    if message["parent_tool_use_id"].is_string() {
        return Some(Vec::new());
    }
    Some(match kind {
        "system" if message["subtype"] == "init" => vec![Event::Session(text(&message, "session_id"))],
        "stream_event" => stream_event(&message["event"]).into_iter().collect(),
        "assistant" => message["message"]["content"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|block| match block["type"].as_str()? {
                "text" => Some(Event::Text(text(block, "text"))),
                // The question itself is shown, so don't mention it twice.
                "tool_use" if block["name"] == "AskUserQuestion" => None,
                "tool_use" => Some(Event::Tool(describe(
                    &text(block, "name"),
                    &block["input"],
                    project,
                ))),
                _ => None,
            })
            .collect(),
        "control_response" => control_response(&message["response"]).into_iter().collect(),
        "control_request" => vec![control_request(&message)],
        "control_cancel_request" => vec![Event::Cancelled(text(&message, "request_id"))],
        "result" => {
            let failed = message["is_error"] == true || message["subtype"] != "success";
            let reason = message["result"].as_str().or(message["errors"][0].as_str());
            vec![Event::Done(failed.then(|| {
                reason
                    .or(message["subtype"].as_str())
                    .unwrap_or("unknown error")
                    .to_owned()
            }))]
        }
        _ => Vec::new(),
    })
}

fn stream_event(event: &Value) -> Option<Event> {
    match event["type"].as_str()? {
        "content_block_start" if event["content_block"]["type"] == "text" => Some(Event::TextStarted),
        "content_block_delta" if event["delta"]["type"] == "text_delta" => {
            Some(Event::TextAdded(text(&event["delta"], "text")))
        }
        _ => None,
    }
}

fn control_response(response: &Value) -> Option<Event> {
    match response["request_id"].as_str()? {
        INITIALIZE => Some(Event::Models(models(response["response"]["models"].as_array()?))),
        SET_MODEL if response["subtype"] == "error" => Some(Event::ModelRefused(text(response, "error"))),
        _ => None,
    }
}

/// The current models, without the older versions that Claude Code marks as "overflow".
fn models(all: &[Value]) -> Vec<Model> {
    let current: Vec<_> = all.iter().filter(|model| model["overflow"] != true).collect();
    let mut found = Vec::new();
    for (index, model) in current.iter().enumerate() {
        let same = |other: &&&Value| other["resolvedModel"] == model["resolvedModel"];
        // The default is also in the list under its own name; show it once, with that name.
        if model["resolvedModel"].is_string() && current[..index].iter().any(|other| same(&other)) {
            continue;
        }
        let twin = current[index + 1..]
            .iter()
            .find(same)
            .filter(|_| model["value"] == DEFAULT_MODEL);
        found.push(Model {
            value: text(model, "value"),
            name: match twin {
                Some(twin) => format!("{} (default)", text(twin, "displayName")),
                None => text(model, "displayName"),
            },
            description: text(twin.unwrap_or(model), "description"),
        });
    }
    found
}

fn control_request(message: &Value) -> Event {
    let (id, request) = (text(message, "request_id"), &message["request"]);
    if request["subtype"] != "can_use_tool" {
        return Event::Unsupported(id);
    }
    Event::Request(Request {
        id,
        tool: text(request, "tool_name"),
        input: request["input"].clone(),
        suggestions: request["permission_suggestions"].clone(),
    })
}

/// One line that says what a tool does.
pub fn describe(tool: &str, input: &Value, project: &Path) -> String {
    let first = |keys: &[&str]| {
        let found = keys
            .iter()
            .find_map(|key| input[key].as_str())
            .unwrap_or_default();
        let line = found.lines().next().unwrap_or_default();
        let short: String = line.chars().take(120).collect();
        if short.len() < found.trim_end().len() {
            short + "…"
        } else {
            short
        }
    };
    let file = || {
        let path = first(&["file_path", "notebook_path", "path"]);
        let inside = Path::new(&path)
            .strip_prefix(project)
            .map(|p| p.display().to_string());
        inside.unwrap_or(path)
    };
    match tool {
        "Bash" => format!("Run: {}", first(&["description", "command"])),
        "Write" => format!("Write {}", file()),
        "Edit" | "NotebookEdit" => format!("Edit {}", file()),
        "Read" if file().contains(&format!("/{}/view-", crate::APP_ID)) => "Look at the 3D view".to_owned(),
        "Read" => format!("Read {}", file()),
        "WebSearch" => format!("Search the web: {}", first(&["query"])),
        "WebFetch" => format!("Open {}", first(&["url"])),
        "Skill" => format!("Use skill {}", first(&["skill"])),
        "Agent" | "Task" => format!("Start a helper: {}", first(&["description"])),
        other => other.to_owned(),
    }
}

/// What exactly a permission is asked for.
pub fn details(request: &Request) -> String {
    let input = &request.input;
    if let (Some(old), Some(new)) = (input["old_string"].as_str(), input["new_string"].as_str()) {
        let marked = |sign, text: &str| text.lines().map(|l| format!("{sign} {l}\n")).collect::<String>();
        return (marked('-', old) + &marked('+', new)).trim_end().to_owned();
    }
    let shown = ["command", "content", "url", "file_path"]
        .iter()
        .find_map(|key| input[key].as_str().map(str::to_owned));
    shown.unwrap_or_else(|| serde_json::to_string_pretty(input).unwrap_or_default())
}

/// `context` is what the app tells Claude about the window; the user doesn't see it in the chat.
pub fn user_message(text: &str, context: &str) -> String {
    let text = match context {
        "" => text.to_owned(),
        _ => format!("<cad-chat>\n{context}\n</cad-chat>\n\n{text}"),
    };
    json!({"type": "user", "message": {"role": "user", "content": text}}).to_string()
}

pub const DEFAULT_MODEL: &str = "default";
const INITIALIZE: &str = "cadchat-initialize";
const SET_MODEL: &str = "cadchat-model";

/// The answer to this lists the models.
pub fn initialize() -> String {
    json!({"type": "control_request", "request_id": INITIALIZE, "request": {"subtype": "initialize"}})
        .to_string()
}

pub fn set_model(model: &str) -> String {
    json!({"type": "control_request", "request_id": SET_MODEL,
           "request": {"subtype": "set_model", "model": model}})
    .to_string()
}

pub fn interrupt(number: u64) -> String {
    let id = format!("cadchat-{number}");
    json!({"type": "control_request", "request_id": id, "request": {"subtype": "interrupt"}}).to_string()
}

fn respond(id: &str, response: Value) -> String {
    json!({"type": "control_response",
           "response": {"subtype": "success", "request_id": id, "response": response}})
    .to_string()
}

pub fn unsupported(id: &str) -> String {
    json!({"type": "control_response",
           "response": {"subtype": "error", "request_id": id, "error": "Not supported by CAD chat"}})
    .to_string()
}

/// Allow a request; `always` also accepts the suggested rules.
pub fn allow(request: &Request, always: bool) -> String {
    let mut response = json!({"behavior": "allow", "updatedInput": request.input});
    if always && request.suggestions.is_array() {
        response["updatedPermissions"] = request.suggestions.clone();
    }
    respond(&request.id, response)
}

pub fn deny(request: &Request) -> String {
    respond(
        &request.id,
        json!({"behavior": "deny", "message": "The user declined this."}),
    )
}

/// Answer questions; `answers` maps each question to its answer.
pub fn answer(request: &Request, answers: Value) -> String {
    let mut input = request.input.clone();
    input["answers"] = answers;
    respond(&request.id, json!({"behavior": "allow", "updatedInput": input}))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn events(message: Value) -> Vec<Event> {
        parse(&message.to_string(), Path::new("/p")).unwrap()
    }

    fn sent(line: &str) -> Value {
        serde_json::from_str::<Value>(line).unwrap()["response"]["response"].clone()
    }

    #[test]
    fn follows_an_answer() {
        assert_eq!(
            events(json!({"type": "system", "subtype": "init", "session_id": "s1"})),
            [Event::Session("s1".into())]
        );
        let start = json!({"type": "content_block_start", "content_block": {"type": "text", "text": ""}});
        assert_eq!(
            events(json!({"type": "stream_event", "event": start})),
            [Event::TextStarted]
        );
        let delta = json!({"type": "content_block_delta", "delta": {"type": "text_delta", "text": "Hi"}});
        assert_eq!(
            events(json!({"type": "stream_event", "event": delta})),
            [Event::TextAdded("Hi".into())]
        );
        let content = json!([{"type": "text", "text": "Hi there"},
            {"type": "tool_use", "name": "Edit", "input": {"file_path": "/p/models/a.py"}},
            {"type": "tool_use", "name": "AskUserQuestion", "input": {}}]);
        assert_eq!(
            events(json!({"type": "assistant", "message": {"content": content}})),
            [
                Event::Text("Hi there".into()),
                Event::Tool("Edit models/a.py".into())
            ]
        );
        assert_eq!(
            events(json!({"type": "result", "subtype": "success", "is_error": false, "result": "Hi"})),
            [Event::Done(None)]
        );
    }

    #[test]
    fn reports_problems_and_skips_the_rest() {
        assert_eq!(
            events(
                json!({"type": "result", "subtype": "success", "is_error": true, "result": "Not logged in"})
            ),
            [Event::Done(Some("Not logged in".into()))]
        );
        assert!(events(json!({"type": "something new"})).is_empty());
        let helper = json!({"type": "assistant", "parent_tool_use_id": "t",
                            "message": {"content": [{"type": "text", "text": "x"}]}});
        assert!(events(helper).is_empty());
        assert!(parse("bash: claude: command not found", Path::new("/p")).is_none());
    }

    #[test]
    fn answers_requests() {
        let asked = json!({"type": "control_request", "request_id": "r1", "request": {
            "subtype": "can_use_tool", "tool_name": "Bash", "input": {"command": "ls"},
            "permission_suggestions": [{"type": "setMode"}]}});
        let [Event::Request(request)] = &events(asked)[..] else {
            panic!("not a request")
        };
        assert_eq!(details(request), "ls");
        assert_eq!(
            sent(&allow(request, false)),
            json!({"behavior": "allow", "updatedInput": {"command": "ls"}})
        );
        assert_eq!(
            sent(&allow(request, true))["updatedPermissions"],
            json!([{"type": "setMode"}])
        );
        assert_eq!(sent(&deny(request))["behavior"], "deny");
        assert_eq!(
            sent(&answer(request, json!({"Q": "A"})))["updatedInput"]["answers"]["Q"],
            "A"
        );
        let other = json!({"type": "control_request", "request_id": "r2", "request": {"subtype": "new"}});
        assert_eq!(events(other), [Event::Unsupported("r2".into())]);
    }

    #[test]
    fn shows_edits_as_a_comparison() {
        let input = json!({"file_path": "/p/a.py", "old_string": "a = 1\nb", "new_string": "a = 2"});
        let request = Request {
            id: String::new(),
            tool: "Edit".into(),
            input,
            suggestions: Value::Null,
        };
        assert_eq!(details(&request), "- a = 1\n- b\n+ a = 2");
    }

    #[test]
    fn adds_the_context() {
        let content =
            |line: String| serde_json::from_str::<Value>(&line).unwrap()["message"]["content"].clone();
        assert_eq!(content(user_message("hi", "")), "hi");
        assert_eq!(
            content(user_message("hi", "Model: a")),
            "<cad-chat>\nModel: a\n</cad-chat>\n\nhi"
        );
    }

    #[test]
    fn lists_models() {
        let model = |value: &str, id: &str, name: &str| json!({"value": value, "resolvedModel": id, "displayName": name, "description": value});
        let mut old = model("opus-5", "o5", "Opus 5");
        old["overflow"] = json!(true);
        let all = json!([
            model("default", "o6", "Default (recommended)"),
            model("opus", "o6", "Opus 6"),
            model("haiku", "h6", "Haiku 6"),
            old
        ]);
        let answer = |id, response: Value| {
            events(json!({"type": "control_response", "response":
                {"subtype": "success", "request_id": id, "response": response}}))
        };
        let [Event::Models(found)] = &answer(INITIALIZE, json!({"models": all}))[..] else {
            panic!("no models")
        };
        let found: Vec<_> = found
            .iter()
            .map(|m| (m.value.as_str(), m.name.as_str()))
            .collect();
        assert_eq!(found, [("default", "Opus 6 (default)"), ("haiku", "Haiku 6")]);
        assert!(answer(SET_MODEL, Value::Null).is_empty());
        let refused = json!({"type": "control_response", "response":
            {"subtype": "error", "request_id": SET_MODEL, "error": "not found"}});
        assert_eq!(events(refused), [Event::ModelRefused("not found".into())]);
    }

    #[test]
    fn shortens_long_commands() {
        let input = json!({"command": format!("{}é\nsecond line", "x".repeat(119))});
        assert_eq!(
            describe("Bash", &input, Path::new("/p")),
            format!("Run: {}é…", "x".repeat(119))
        );
    }
}
