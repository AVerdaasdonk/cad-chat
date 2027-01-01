use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    println!("cargo::rustc-link-lib=KF6I18nQml");
    // Not with qt_module: that only looks next to the rest of Qt, and a Flatpak has it in /app.
    println!("cargo::rustc-link-lib=Qt6WebEngineQuick");

    let module = QmlModule::new("org.dutchsoftware.cadchat").qml_files([
        "qml/Main.qml",
        "qml/ChatView.qml",
        "qml/NewProjectDialog.qml",
        "qml/RequestCard.qml",
    ]);
    let builder = CxxQtBuilder::new_qml_module(module).files(["src/chat.rs", "src/qt.rs", "src/workshop.rs"]);
    // SAFETY: only adds include paths, for klocalizedqmlcontext.h.
    unsafe {
        builder.cc_builder(|cc| {
            cc.include("/usr/include/KF6/KI18n");
            // Newer KDE Frameworks (seen in 6.33) keep klocalizedqmlcontext.h here.
            cc.include("/usr/include/KF6/KI18nQml");
            cc.include("/usr/include/QtQmlIntegration");
        })
    }
    .build();
}
