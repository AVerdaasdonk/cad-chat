import QtCore
import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Dialogs
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.dutchsoftware.cadchat

/// Asks for the name and place of a new project.
Kirigami.Dialog {
    id: root

    required property Workshop workshop
    property url location

    title: "New project"
    preferredWidth: Kirigami.Units.gridUnit * 28
    padding: Kirigami.Units.largeSpacing
    standardButtons: Kirigami.Dialog.Cancel

    function create() {
        const problem = workshop.createProject(location, name.text);
        message.text = problem;
        if (problem === "")
            close();
    }

    onOpened: {
        message.text = "";
        name.clear();
        name.forceActiveFocus();
        // Next to the current project.
        const project = workshop.project;
        location = project === "" ? StandardPaths.writableLocation(StandardPaths.HomeLocation)
                                  : "file://" + encodeURI(project.slice(0, project.lastIndexOf("/")) || "/");
    }

    customFooterActions: Kirigami.Action {
        text: "Create"
        icon.name: "folder-new"
        enabled: name.text.trim() !== ""
        onTriggered: root.create()
    }

    FolderDialog {
        id: folderDialog
        title: "Where should the project folder go?"
        currentFolder: root.location
        onAccepted: root.location = selectedFolder
    }

    ColumnLayout {
        Kirigami.InlineMessage {
            id: message
            Layout.fillWidth: true
            type: Kirigami.MessageType.Error
            visible: text !== ""
        }
        Controls.Label {
            text: "Name"
        }
        Controls.TextField {
            id: name
            Accessible.name: "Project name"
            Layout.fillWidth: true
            placeholderText: "For example: kitchen"
            onAccepted: if (text.trim() !== "") root.create()
        }
        Controls.Label {
            text: "Location"
        }
        RowLayout {
            Controls.Label {
                Layout.fillWidth: true
                text: decodeURIComponent(root.location.toString().replace("file://", ""))
                elide: Text.ElideMiddle
            }
            Controls.Button {
                text: "Change…"
                onClicked: folderDialog.open()
            }
        }
        Controls.Label {
            Layout.fillWidth: true
            text: "The app makes a new folder with the tools for Claude and its own Python. This can take a few minutes the first time."
            wrapMode: Text.Wrap
            opacity: 0.7
        }
    }
}
