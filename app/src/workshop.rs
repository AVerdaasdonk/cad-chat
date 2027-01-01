//! The models: building them, following changes and showing them in the viewer.

use crate::helper::Helper;
use crate::project::{self, Event};
use crate::{host, port};
use core::pin::Pin;
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{CaseSensitivity, QString, QStringList, QUrl};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qstringlist.h");
        type QStringList = cxx_qt_lib::QStringList;
        include!("cxx-qt-lib/qurl.h");
        type QUrl = cxx_qt_lib::QUrl;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QStringList, models)]
        #[qproperty(QString, model)]
        #[qproperty(QString, status)]
        #[qproperty(bool, failed)]
        #[qproperty(QString, viewer_url, cxx_name = "viewerUrl")]
        /// Empty if no usable project folder has been chosen
        #[qproperty(QString, project)]
        type Workshop = super::WorkshopRust;

        #[qsignal]
        fn logged(self: Pin<&mut Self>, line: QString);

        /// Start the viewer and show `model` if it still exists.
        #[qinvokable]
        fn start(self: Pin<&mut Self>, model: &QString);
        /// The viewer page can receive models now.
        #[qinvokable]
        #[cxx_name = "pageReady"]
        fn page_ready(self: Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name = "refreshModels"]
        fn refresh_models(self: Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name = "showModel"]
        fn show_model(self: Pin<&mut Self>, name: &QString);
        #[qinvokable]
        fn build(self: Pin<&mut Self>);
        /// Where to save the picture of the 3D view that Claude can look at.
        #[qinvokable]
        #[cxx_name = "viewFile"]
        fn view_file(&self) -> QString;
        #[qinvokable]
        fn exports(&self) -> QStringList;
        #[qinvokable]
        #[cxx_name = "openExport"]
        fn open_export(self: Pin<&mut Self>, name: &QString);
        /// Use another project folder. Returns what is wrong with it, or nothing.
        #[qinvokable]
        #[cxx_name = "chooseProject"]
        fn choose_project(self: Pin<&mut Self>, folder: &QUrl) -> QString;
    }

    impl cxx_qt::Threading for Workshop {}
}

#[derive(Default)]
pub struct WorkshopRust {
    models: QStringList,
    model: QString,
    status: QString,
    failed: bool,
    viewer_url: QString,
    project: QString,

    viewer: Option<Helper>,
    /// Counts viewers, for the same reason as build_number
    viewer_number: u64,
    watcher: Option<Helper>,
    builder: Option<Helper>,
    /// Counts builds, to ignore the result of one that has been replaced
    build_number: u64,
}

impl Drop for WorkshopRust {
    fn drop(&mut self) {
        // run_model.py keeps the last model of each viewer here.
        self.builder = None;
        self.watcher = None;
        if let Some(folder) = host::shared_folder() {
            let _ = std::fs::remove_file(folder.join(format!("cad-last-model-{}", port())));
            let _ = std::fs::remove_file(folder.join(format!("view-{}.png", port())));
        }
    }
}

impl qobject::Workshop {
    fn start(mut self: Pin<&mut Self>, model: &QString) {
        let Some(project) = project::load() else {
            return self.report("No project folder chosen", false);
        };
        self.as_mut()
            .set_project(QString::from(&*project.to_string_lossy()));
        self.as_mut().refresh_models();
        if self.models().contains(model, CaseSensitivity::CaseSensitive) {
            self.as_mut().set_model(model.clone());
        }
        self.start_viewer();
    }

    fn choose_project(mut self: Pin<&mut Self>, folder: &QUrl) -> QString {
        let folder = PathBuf::from(folder.to_local_file().unwrap_or_default().to_string());
        if !project::is_project(&folder) {
            return QString::from("This folder has no watch.py and models folder.");
        }
        if let Err(error) = project::save(&folder) {
            return QString::from(&format!("The choice could not be saved: {error}"));
        }
        {
            let mut state = self.as_mut().rust_mut();
            state.build_number += 1;
            state.viewer_number += 1;
            state.builder = None;
            state.watcher = None;
            state.viewer = None;
        }
        self.as_mut().set_viewer_url(QString::default());
        self.start(&QString::default());
        QString::default()
    }

    fn folder(&self) -> PathBuf {
        PathBuf::from(self.project().to_string())
    }

    /// The project's own Python, so that stopping it does not go through uv.
    fn python(&self, arguments: &[&str]) -> Command {
        let folder = self.folder();
        let mut command = host::command(&folder);
        command
            .arg(folder.join(".venv/bin/python"))
            .arg("-u")
            .args(arguments);
        command
    }

    fn start_viewer(mut self: Pin<&mut Self>) {
        self.as_mut().report("Starting the viewer…", false);
        let (port, number) = (port(), self.viewer_number);
        let command = self.python(&[
            "-m",
            "ocp_viewer",
            "--host",
            "127.0.0.1",
            "--port",
            &port.to_string(),
        ]);
        let (lines, ended) = (self.qt_thread(), self.qt_thread());
        let viewer = Helper::start(
            command,
            move |line| {
                let _ = lines.queue(move |workshop| workshop.log(&line));
            },
            move |_| {
                let _ = ended.queue(move |workshop| {
                    if workshop.viewer_number == number {
                        workshop.report("The viewer stopped, see the log", true);
                    }
                });
            },
        );
        match viewer {
            Ok(viewer) => self.as_mut().rust_mut().viewer = Some(viewer),
            Err(error) => return self.report(&format!("The viewer did not start: {error}"), true),
        }

        let ready = self.qt_thread();
        thread::spawn(move || {
            for _ in 0..240 {
                if TcpStream::connect(("127.0.0.1", port)).is_ok() {
                    let url = format!("http://127.0.0.1:{port}/viewer");
                    let _ = ready.queue(move |workshop| workshop.set_viewer_url(QString::from(&url)));
                    return;
                }
                thread::sleep(Duration::from_millis(250));
            }
            let _ = ready.queue(|workshop| workshop.report("The viewer did not start, see the log", true));
        });
    }

    fn page_ready(mut self: Pin<&mut Self>) {
        self.as_mut().build();
        if self.watcher.is_some() {
            return;
        }
        let lines = self.qt_thread();
        let watcher = Helper::start(
            self.python(&["watch.py"]),
            move |line| {
                let _ = lines.queue(move |workshop| workshop.watcher_said(&line));
            },
            |_| (),
        );
        match watcher {
            Ok(watcher) => self.rust_mut().watcher = Some(watcher),
            Err(error) => self.report(&format!("Saved changes are not followed: {error}"), true),
        }
    }

    fn watcher_said(mut self: Pin<&mut Self>, line: &str) {
        self.as_mut().log(line);
        match project::watcher_event(line) {
            Some(Event::Started(name)) => {
                self.as_mut().refresh_models();
                self.as_mut().set_model(QString::from(name));
                self.report(&format!("Building {name}…"), false);
            }
            Some(Event::Finished { ok }) => self.build_ended(ok),
            None => (),
        }
    }

    fn refresh_models(mut self: Pin<&mut Self>) {
        let names = project::models(&self.folder());
        let current = self.model().to_string();
        let selected = names.iter().find(|name| **name == current).or(names.first());
        let selected = QString::from(selected.map_or("", String::as_str));
        self.as_mut()
            .set_models(names.iter().map(QString::from).collect());
        self.set_model(selected);
    }

    fn show_model(mut self: Pin<&mut Self>, name: &QString) {
        self.as_mut().set_model(name.clone());
        self.build();
    }

    fn build(mut self: Pin<&mut Self>) {
        let model = self.model().to_string();
        if model.is_empty() {
            return self.report("No models yet", false);
        }
        self.as_mut().report(&format!("Building {model}…"), false);
        let number = self.build_number + 1;
        {
            let mut state = self.as_mut().rust_mut();
            state.build_number = number;
            state.builder = None; // stops a build that is still running
        }
        let (lines, ended) = (self.qt_thread(), self.qt_thread());
        let builder = Helper::start(
            self.python(&["tools/run_model.py", &format!("models/{model}.py")]),
            move |line| {
                let _ = lines.queue(move |workshop| workshop.log(&line));
            },
            move |ok| {
                let _ = ended.queue(move |workshop| {
                    if workshop.build_number == number {
                        workshop.build_ended(ok);
                    }
                });
            },
        );
        match builder {
            Ok(builder) => self.rust_mut().builder = Some(builder),
            Err(error) => self.report(&format!("Python did not start: {error}"), true),
        }
    }

    fn build_ended(self: Pin<&mut Self>, ok: bool) {
        let model = self.model().to_string();
        let text = if ok {
            format!("{model} is up to date")
        } else {
            format!("{model} failed, see the log")
        };
        self.report(&text, !ok);
    }

    fn view_file(&self) -> QString {
        let folder = host::shared_folder().unwrap_or_default();
        QString::from(&*folder.join(format!("view-{}.png", port())).to_string_lossy())
    }

    fn exports(&self) -> QStringList {
        project::exports(&self.folder())
            .iter()
            .map(QString::from)
            .collect()
    }

    fn open_export(self: Pin<&mut Self>, name: &QString) {
        let file = self.folder().join("exports").join(format!("{name}.stl"));
        // Not with host::command: Bambu Studio should stay open when this app closes.
        let started = Command::new("flatpak-spawn")
            .args(["--host", "flatpak", "run", "com.bambulab.BambuStudio"])
            .arg(file)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        match started {
            Ok(mut child) => {
                thread::spawn(move || child.wait());
            }
            Err(error) => self.report(&format!("Bambu Studio did not start: {error}"), true),
        }
    }

    fn report(mut self: Pin<&mut Self>, text: &str, failed: bool) {
        debug(&format!("Status: {text}"));
        self.as_mut().set_status(QString::from(text));
        self.set_failed(failed);
    }

    fn log(self: Pin<&mut Self>, line: &str) {
        // ocp_viewer prints a "+" for every part it sends; that is only noise here
        let line = line.trim_start_matches('+');
        if !line.trim().is_empty() {
            debug(line);
            self.logged(QString::from(line));
        }
    }
}

/// Printed when CADCHAT_DEBUG is set.
fn debug(text: &str) {
    if std::env::var_os("CADCHAT_DEBUG").is_some() {
        eprintln!("cadchat: {text}");
    }
}
