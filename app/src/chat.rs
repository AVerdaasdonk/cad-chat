//! The conversation with Claude Code.

use crate::chats::{self, Chat as SavedChat, Entry};
use crate::claude::{self, Event, Request};
use crate::helper::Helper;
use crate::{host, project};
use core::pin::Pin;
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::path::PathBuf;

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        /// The QML side keeps a list of entries in step with the signals.
        #[qobject]
        #[qml_element]
        #[qproperty(bool, busy)]
        /// What Claude is waiting for, as JSON; empty if nothing.
        #[qproperty(QString, request)]
        /// The models to choose from, as JSON; empty until Claude Code has told them.
        #[qproperty(QString, models)]
        #[qproperty(QString, model)]
        type Chat = super::ChatRust;

        #[qsignal]
        fn added(self: Pin<&mut Self>, kind: QString, text: QString);
        #[qsignal]
        fn changed(self: Pin<&mut Self>, index: i32, text: QString);
        #[qsignal]
        fn cleared(self: Pin<&mut Self>);

        /// Start Claude Code already, to learn which models there are.
        #[qinvokable]
        fn prepare(self: Pin<&mut Self>);
        /// Use another model from the next message on.
        #[qinvokable]
        #[cxx_name = "chooseModel"]
        fn choose_model(self: Pin<&mut Self>, model: &QString);
        /// Send a message; `context` tells Claude what the window shows.
        #[qinvokable]
        fn send(self: Pin<&mut Self>, text: &QString, context: &QString);
        #[qinvokable]
        fn stop(self: Pin<&mut Self>);
        /// Allow or decline what Claude asked for; `always` also stops it from asking again.
        #[qinvokable]
        fn decide(self: Pin<&mut Self>, allow: bool, always: bool);
        /// Answer Claude's questions with a JSON object of question to answer.
        #[qinvokable]
        fn answer(self: Pin<&mut Self>, answers: &QString);
        /// Start a new conversation.
        #[qinvokable]
        fn reset(self: Pin<&mut Self>);
        /// Earlier conversations, as a JSON list.
        #[qinvokable]
        fn earlier(&self) -> QString;
        #[qinvokable]
        fn open(self: Pin<&mut Self>, session: &QString);
    }

    impl cxx_qt::Threading for Chat {}
}

#[derive(Default)]
pub struct ChatRust {
    busy: bool,
    request: QString,
    models: QString,
    model: QString,

    claude: Option<Helper>,
    /// Counts Claude processes, to ignore messages from one that has been replaced
    number: u64,
    project: PathBuf,
    session: String,
    entries: Vec<Entry>,
    /// The last entry is still being written
    writing: bool,
    stopping: bool,
    requests: VecDeque<Request>,
    /// The last output that wasn't a message, usually the reason of a failure
    problem: String,
}

impl qobject::Chat {
    fn prepare(mut self: Pin<&mut Self>) {
        if self.claude.is_none() && project::load().is_some() {
            // A failure is reported when the user sends a message.
            let _ = self.as_mut().start();
        }
    }

    fn choose_model(mut self: Pin<&mut Self>, model: &QString) {
        self.as_mut().set_model(model.clone());
        self.write(&claude::set_model(&model.to_string()));
    }

    fn send(mut self: Pin<&mut Self>, text: &QString, context: &QString) {
        let text = text.to_string();
        if self.busy || text.trim().is_empty() {
            return;
        }
        self.as_mut().add("user", text.trim());
        if self.claude.is_none()
            && let Err(error) = self.as_mut().start()
        {
            return self.add("error", &format!("Claude Code did not start: {error}"));
        }
        self.as_mut().set_busy(true);
        self.write(&claude::user_message(text.trim(), &context.to_string()));
    }

    fn start(mut self: Pin<&mut Self>) -> Result<(), String> {
        if self.project.as_os_str().is_empty() {
            self.as_mut().rust_mut().project = project::load().ok_or("no project folder")?;
        }
        let mut command = host::login_command(&self.project);
        command.args(claude::ARGUMENTS);
        if let Some(shared) = host::shared_folder() {
            // The picture of the 3D view is there.
            command.arg(format!("--add-dir={}", shared.display()));
        }
        if !self.session.is_empty() {
            command.args(["--resume", &self.session]);
        }
        let number = self.number + 1;
        let (lines, ended) = (self.qt_thread(), self.qt_thread());
        let folder = self.project.clone();
        let helper = Helper::start(
            command,
            move |line| {
                let events = claude::parse(&line, &folder);
                let _ = lines.queue(move |mut chat| {
                    if chat.number != number {
                        return;
                    }
                    match events {
                        Some(events) => events.into_iter().for_each(|event| chat.as_mut().handle(event)),
                        None if !line.trim().is_empty() => chat.rust_mut().problem = line,
                        None => (),
                    }
                });
            },
            move |_| {
                let _ = ended.queue(move |chat| {
                    if chat.number == number {
                        chat.claude_ended();
                    }
                });
            },
        )
        .map_err(|error| error.to_string())?;
        {
            let mut state = self.as_mut().rust_mut();
            state.number = number;
            state.problem.clear();
            state.claude = Some(helper);
        }
        self.as_mut().write(&claude::initialize());
        let model = self.model().to_string();
        if !model.is_empty() && model != claude::DEFAULT_MODEL {
            self.write(&claude::set_model(&model));
        }
        Ok(())
    }

    fn write(mut self: Pin<&mut Self>, line: &str) {
        // If this fails, Claude has ended, and claude_ended reports that.
        if let Some(claude) = &mut self.as_mut().rust_mut().claude {
            let _ = claude.send(line);
        }
    }

    fn handle(mut self: Pin<&mut Self>, event: Event) {
        match event {
            Event::Session(session) => self.rust_mut().session = session,
            Event::TextStarted => {
                self.as_mut().add("assistant", "");
                self.rust_mut().writing = true;
            }
            Event::TextAdded(more) if self.writing => {
                let mut text = self.entries.last().map(|e| e.text.clone()).unwrap_or_default();
                text += &more;
                self.replace_last(text);
            }
            Event::TextAdded(_) => (),
            Event::Text(text) if self.writing => {
                self.as_mut().replace_last(text);
                self.rust_mut().writing = false;
            }
            Event::Text(text) => self.add("assistant", &text),
            Event::Tool(description) => self.add("tool", &description),
            Event::Request(request) => {
                self.as_mut().rust_mut().requests.push_back(request);
                self.show_request();
            }
            Event::Cancelled(id) => {
                self.as_mut()
                    .rust_mut()
                    .requests
                    .retain(|request| request.id != id);
                self.show_request();
            }
            Event::Unsupported(id) => self.write(&claude::unsupported(&id)),
            Event::Models(models) => {
                let models = serde_json::to_string(&models).unwrap_or_default();
                self.set_models(QString::from(&models));
            }
            Event::ModelRefused(reason) => {
                self.as_mut().set_model(QString::from(claude::DEFAULT_MODEL));
                self.add("error", &format!("{reason}. Using the default model."));
            }
            Event::Done(error) => {
                if self.stopping {
                    self.as_mut().add("tool", "Stopped");
                } else if let Some(error) = error {
                    self.as_mut().add("error", &error);
                }
                self.finish();
            }
        }
    }

    fn claude_ended(mut self: Pin<&mut Self>) {
        if self.busy {
            let problem = self.problem.clone();
            let reason = if problem.is_empty() {
                "no reason given"
            } else {
                &problem
            };
            self.as_mut()
                .add("error", &format!("Claude Code stopped: {reason}"));
        }
        self.as_mut().rust_mut().claude = None;
        self.finish();
    }

    /// The turn is over.
    fn finish(mut self: Pin<&mut Self>) {
        {
            let mut state = self.as_mut().rust_mut();
            state.writing = false;
            state.stopping = false;
            state.requests.clear();
        }
        self.as_mut().show_request();
        self.as_mut().set_busy(false);
        self.save();
    }

    fn save(&self) {
        if self.session.is_empty() || self.entries.is_empty() {
            return;
        }
        let chat = SavedChat {
            session: self.session.clone(),
            project: self.project.clone(),
            entries: self.entries.clone(),
        };
        if let Some(folder) = chats::folder()
            && let Err(error) = chat.save(&folder)
        {
            eprintln!("The chat could not be saved: {error}");
        }
    }

    fn stop(mut self: Pin<&mut Self>) {
        if self.busy && !self.stopping {
            self.as_mut().rust_mut().stopping = true;
            let number = self.number;
            self.write(&claude::interrupt(number));
        }
    }

    fn show_request(self: Pin<&mut Self>) {
        let shown = self.requests.front().map(|request| {
            let questions = request.tool == "AskUserQuestion";
            json!({
                "questions": if questions { request.input["questions"].clone() } else { Value::Null },
                "title": claude::describe(&request.tool, &request.input, &self.project),
                "details": claude::details(request),
                "canRemember": request.suggestions.as_array().is_some_and(|list| !list.is_empty()),
            })
            .to_string()
        });
        self.set_request(QString::from(&shown.unwrap_or_default()));
    }

    fn respond(mut self: Pin<&mut Self>, make: impl FnOnce(&Request) -> String) {
        let Some(request) = self.as_mut().rust_mut().requests.pop_front() else {
            return;
        };
        self.as_mut().write(&make(&request));
        self.show_request();
    }

    fn decide(mut self: Pin<&mut Self>, allow: bool, always: bool) {
        if !allow {
            self.as_mut().add("tool", "Declined");
        }
        self.respond(|request| {
            if allow {
                claude::allow(request, always)
            } else {
                claude::deny(request)
            }
        });
    }

    fn answer(mut self: Pin<&mut Self>, answers: &QString) {
        let answers: Value = serde_json::from_str(&answers.to_string()).unwrap_or_default();
        let lines = answers.as_object().into_iter().flatten();
        let text: Vec<_> = lines
            .map(|(q, a)| format!("{q}\n{}", a.as_str().unwrap_or_default()))
            .collect();
        self.as_mut().add("user", &text.join("\n\n"));
        self.respond(|request| claude::answer(request, answers));
    }

    fn reset(mut self: Pin<&mut Self>) {
        self.save();
        {
            let mut state = self.as_mut().rust_mut();
            let number = state.number + 1;
            *state = ChatRust {
                number,
                models: state.models.clone(),
                model: state.model.clone(),
                ..Default::default()
            };
        }
        self.as_mut().busy_changed();
        self.as_mut().request_changed();
        self.cleared();
    }

    fn earlier(&self) -> QString {
        let list = match (chats::folder(), project::load()) {
            (Some(folder), Some(project)) => chats::list(&folder, &project),
            _ => Vec::new(),
        };
        QString::from(&serde_json::to_string(&list).unwrap_or_default())
    }

    fn open(mut self: Pin<&mut Self>, session: &QString) {
        self.as_mut().reset();
        let folder = chats::folder().unwrap_or_default();
        match SavedChat::load(&folder, &session.to_string()) {
            Ok(chat) => {
                {
                    let mut state = self.as_mut().rust_mut();
                    state.session = chat.session;
                    state.project = chat.project;
                }
                for entry in chat.entries {
                    self.as_mut().add(&entry.kind, &entry.text);
                }
            }
            Err(error) => self.add("error", &format!("This chat could not be opened: {error}")),
        }
    }

    fn add(mut self: Pin<&mut Self>, kind: &str, text: &str) {
        self.as_mut().rust_mut().writing = false;
        self.as_mut().rust_mut().entries.push(Entry {
            kind: kind.into(),
            text: text.into(),
        });
        self.added(QString::from(kind), QString::from(text));
    }

    fn replace_last(mut self: Pin<&mut Self>, text: String) {
        let shown = QString::from(&text);
        if let Some(last) = self.as_mut().rust_mut().entries.last_mut() {
            last.text = text;
        }
        let index = self.entries.len() as i32 - 1;
        self.changed(index, shown);
    }
}
