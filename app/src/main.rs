//! CAD chat: chat with Claude Code next to a live view of the 3D model.

mod chat;
mod chats;
mod claude;
mod helper;
mod host;
mod project;
mod qt;
mod workshop;

use cxx_qt_lib::{
    QGuiApplication, QMap, QMapPair_QString_QVariant, QQmlApplicationEngine, QQuickStyle, QString, QUrl,
    QVariant,
};
use cxx_qt_lib_extras::QApplication;
use std::net::TcpListener;
use std::process::ExitCode;
use std::sync::OnceLock;

pub const APP_ID: &str = "org.dutchsoftware.cadchat";

static PORT: OnceLock<u16> = OnceLock::new();

/// The port of our viewer. It serves one page only, so every window uses its own.
pub fn port() -> u16 {
    *PORT.get_or_init(|| {
        let listener = TcpListener::bind(("127.0.0.1", 0));
        // If this fails, so will the viewer, and that is reported.
        listener
            .and_then(|l| l.local_addr())
            .map_or(3939, |address| address.port())
    })
}

/// The text after "--ask": a message to send right away.
fn first_message() -> String {
    let mut arguments = std::env::args().skip(1);
    arguments
        .find(|a| a == "--ask")
        .and_then(|_| arguments.next())
        .unwrap_or_default()
}

fn main() -> ExitCode {
    qt::initialize();
    let mut app = QApplication::new();
    app.pin_mut().set_application_name(&QString::from("cadchat"));
    app.pin_mut()
        .set_organization_name(&QString::from("dutchsoftware"));
    app.pin_mut()
        .set_application_version(&QString::from(env!("CARGO_PKG_VERSION")));
    // Plasma uses this to find the icon.
    QGuiApplication::set_desktop_file_name(&QString::from(APP_ID));
    if std::env::var_os("QT_QUICK_CONTROLS_STYLE").is_none() {
        QQuickStyle::set_style(&QString::from("org.kde.desktop"));
    }

    let mut properties = QMap::<QMapPair_QString_QVariant>::default();
    properties.insert(
        QString::from("firstMessage"),
        QVariant::from(&QString::from(&first_message())),
    );

    let mut engine = QQmlApplicationEngine::new();
    qt::set_up_translations(engine.pin_mut());
    engine.pin_mut().set_initial_properties(&properties);
    engine
        .pin_mut()
        .load(&QUrl::from("qrc:/qt/qml/org/dutchsoftware/cadchat/qml/Main.qml"));
    ExitCode::from(u8::try_from(app.pin_mut().exec()).unwrap_or(1))
}
