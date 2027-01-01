import QtCore
import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Dialogs
import QtQuick.Layouts
import QtWebEngine
import org.kde.kirigami as Kirigami
import org.dutchsoftware.cadchat

Kirigami.ApplicationWindow {
    id: root

    /// A message to send right away, from the command line.
    property string firstMessage

    title: "CAD chat"
    width: Kirigami.Units.gridUnit * 80
    height: Kirigami.Units.gridUnit * 48
    minimumWidth: Kirigami.Units.gridUnit * 40
    minimumHeight: Kirigami.Units.gridUnit * 25

    function folderUrl(path) {
        return "file://" + encodeURI(path);
    }

    function selectModel(box) {
        box.currentIndex = workshop.models.indexOf(workshop.model);
    }

    /// Passes on what the user sees, so that Claude understands "this model".
    function describeWindow(done) {
        const lines = [`Open model: ${workshop.model === "" ? "none" : `models/${workshop.model}.py`}`,
                       `Status: ${workshop.status}`];
        if (workshop.failed)
            lines.push("End of the log:", log.text.slice(-2000));
        const file = workshop.viewFile();
        const grabbing = workshop.viewerUrl.toString() !== "" && viewer.grabToImage(result => {
            if (result.saveToFile(file))
                lines.push(`Picture of the 3D view at this moment: ${file}`);
            done(lines.join("\n"));
        });
        if (!grabbing)
            done(lines.join("\n"));
    }

    Workshop {
        id: workshop
        onLogged: line => log.append(line)
        onFailedChanged: if (failed) logAction.checked = true
        // A chat belongs to one project.
        onProjectChanged: {
            chat.reset();
            chat.prepare();
        }
    }

    Chat {
        id: chat
        model: settings.chatModel
        onModelChanged: settings.chatModel = model
    }

    // Waits for the first model, so that Claude can see it too.
    Timer {
        id: firstMessageTimer
        running: root.firstMessage !== "" && !workshop.status.endsWith("…")
        interval: 1000
        onTriggered: {
            const text = root.firstMessage;
            root.firstMessage = "";
            root.describeWindow(context => chat.send(text, context));
        }
    }

    Settings {
        id: settings
        property alias width: root.width
        property alias height: root.height
        property string model
        property string chatModel: "default"
        property var split
    }

    Component.onCompleted: {
        if (settings.split)
            splitView.restoreState(settings.split);
        workshop.start(settings.model);
    }
    onClosing: {
        settings.model = workshop.model;
        settings.split = splitView.saveState();
    }

    FolderDialog {
        id: folderDialog
        title: "Choose the project folder"
        currentFolder: workshop.project === "" ? "" : root.folderUrl(workshop.project)
        onAccepted: {
            const problem = workshop.chooseProject(selectedFolder);
            if (problem)
                root.showPassiveNotification(problem, "long");
        }
    }

    NewProjectDialog {
        id: newProjectDialog
        workshop: workshop
    }

    Controls.Menu {
        id: exportMenu
        Controls.MenuItem {
            text: "No STL files yet"
            enabled: false
            visible: exportItems.count === 0
            height: visible ? implicitHeight : 0
        }
        Instantiator {
            id: exportItems
            delegate: Controls.MenuItem {
                required property string modelData
                text: modelData
                onTriggered: workshop.openExport(modelData)
            }
            onObjectAdded: (index, item) => exportMenu.addItem(item)
            onObjectRemoved: (index, item) => exportMenu.removeItem(item)
        }
    }

    Kirigami.Dialog {
        id: earlierDialog
        title: "Earlier chats"
        preferredWidth: Kirigami.Units.gridUnit * 30
        preferredHeight: Kirigami.Units.gridUnit * 24
        standardButtons: Kirigami.Dialog.NoButton

        ListView {
            id: earlierList
            delegate: Controls.ItemDelegate {
                required property var modelData
                width: ListView.view.width
                text: modelData.title
                // Qt gives list items no press action for screen readers.
                Accessible.onPressAction: click()
                onClicked: {
                    earlierDialog.close();
                    chat.open(modelData.session);
                }
            }
            Kirigami.PlaceholderMessage {
                anchors.centerIn: parent
                visible: earlierList.count === 0
                text: "No earlier chats"
            }
        }
    }

    pageStack.globalToolBar.style: Kirigami.ApplicationHeaderStyle.ToolBar
    pageStack.initialPage: Kirigami.Page {
        title: "CAD chat"
        padding: 0

        actions: [
            Kirigami.Action {
                displayComponent: Controls.ComboBox {
                    id: modelBox
                    Accessible.name: "Model"
                    enabled: count > 0
                    model: workshop.models
                    implicitContentWidthPolicy: Controls.ComboBox.WidestText
                    Component.onCompleted: root.selectModel(modelBox)
                    onPressedChanged: if (pressed) workshop.refreshModels()
                    onActivated: workshop.showModel(currentText)
                    Connections {
                        target: workshop
                        function onModelsChanged() { root.selectModel(modelBox); }
                        function onModelChanged() { root.selectModel(modelBox); }
                    }
                }
            },
            Kirigami.Action {
                text: "Rebuild"
                tooltip: "Run the model again and show it"
                icon.name: "view-refresh"
                shortcut: "F5"
                enabled: workshop.project !== ""
                onTriggered: workshop.build()
            },
            Kirigami.Action {
                text: "Open in Bambu Studio"
                icon.name: "document-open"
                enabled: workshop.project !== ""
                onTriggered: {
                    exportItems.model = workshop.exports();
                    exportMenu.popup();
                }
            },
            Kirigami.Action {
                id: logAction
                text: "Log"
                icon.name: "dialog-messages"
                checkable: true
            },
            Kirigami.Action {
                text: "New Chat"
                icon.name: "document-new"
                shortcut: StandardKey.New
                enabled: !chat.busy
                onTriggered: chat.reset()
            },
            Kirigami.Action {
                text: "Earlier Chats"
                icon.name: "view-history"
                enabled: !chat.busy
                onTriggered: {
                    earlierList.model = JSON.parse(chat.earlier());
                    earlierDialog.open();
                }
            },
            Kirigami.Action {
                text: "New Project…"
                icon.name: "folder-new"
                displayHint: Kirigami.DisplayHint.AlwaysHide
                enabled: !chat.busy && !workshop.creating
                onTriggered: newProjectDialog.open()
            },
            Kirigami.Action {
                text: "Project Folder…"
                icon.name: "folder-open"
                displayHint: Kirigami.DisplayHint.AlwaysHide
                enabled: !chat.busy && !workshop.creating
                onTriggered: folderDialog.open()
            }
        ]

        Kirigami.PlaceholderMessage {
            anchors.centerIn: parent
            width: parent.width - Kirigami.Units.gridUnit * 4
            visible: workshop.project === ""
            icon.name: "folder-open"
            text: "Choose your project folder"
            explanation: "A project holds your models. Make a new one, or open a folder that you already have."
            helpfulAction: Kirigami.Action {
                text: "New Project…"
                icon.name: "folder-new"
                enabled: !workshop.creating
                onTriggered: newProjectDialog.open()
            }
            Controls.Button {
                Layout.alignment: Qt.AlignHCenter
                text: "Open Folder…"
                icon.name: "folder-open"
                enabled: !workshop.creating
                onClicked: folderDialog.open()
            }
        }

        Controls.SplitView {
            id: splitView
            anchors.fill: parent
            visible: workshop.project !== ""

            Controls.SplitView {
                orientation: Qt.Vertical
                Controls.SplitView.fillWidth: true
                Controls.SplitView.minimumWidth: Kirigami.Units.gridUnit * 15

                WebEngineView {
                    id: viewer
                    Controls.SplitView.fillHeight: true
                    Controls.SplitView.minimumHeight: Kirigami.Units.gridUnit * 10
                    backgroundColor: Kirigami.Theme.backgroundColor
                    url: workshop.viewerUrl
                    // Keeps the last picture of the page. Without this, the view turns black when the
                    // page is idle and something else in the window changes (Qt 6.11).
                    layer.enabled: true
                    // The viewer only passes on models after its page has sent "L:", so watch for that.
                    userScripts.collection: [{
                        name: "cadchat-ready",
                        injectionPoint: WebEngineScript.DocumentCreation,
                        worldId: WebEngineScript.MainWorld,
                        sourceCode: `
                            const send = WebSocket.prototype.send;
                            WebSocket.prototype.send = function (data) {
                                send.call(this, data);
                                if (typeof data === "string" && data.startsWith("L:")) console.log("cadchat-ready");
                            };`
                    }]
                    onJavaScriptConsoleMessage: (level, message) => {
                        if (message === "cadchat-ready")
                            workshop.pageReady();
                    }
                }
                Controls.ScrollView {
                    visible: logAction.checked
                    Controls.SplitView.preferredHeight: Kirigami.Units.gridUnit * 12
                    Controls.SplitView.minimumHeight: Kirigami.Units.gridUnit * 4

                    Controls.TextArea {
                        id: log
                        Accessible.name: "Log"
                        readOnly: true
                        textFormat: TextEdit.PlainText
                        wrapMode: TextEdit.Wrap
                        font: Kirigami.Theme.fixedWidthFont
                    }
                }
            }

            ChatView {
                chat: chat
                describeWindow: root.describeWindow
                Controls.SplitView.preferredWidth: Kirigami.Units.gridUnit * 30
                Controls.SplitView.minimumWidth: Kirigami.Units.gridUnit * 16
            }
        }

        footer: Controls.Label {
            padding: Kirigami.Units.smallSpacing
            text: workshop.status
            elide: Text.ElideRight
            color: workshop.failed ? Kirigami.Theme.negativeTextColor : Kirigami.Theme.textColor
        }
    }
}
