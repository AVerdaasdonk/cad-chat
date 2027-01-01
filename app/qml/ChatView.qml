import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.dutchsoftware.cadchat

/// The conversation, and the place to type.
ColumnLayout {
    id: root

    required property Chat chat
    /// Calls its argument with a description of the window, for Claude.
    required property var describeWindow

    spacing: 0

    function send() {
        if (chat.busy || input.text.trim() === "")
            return;
        const text = input.text;
        input.clear();
        describeWindow(context => chat.send(text, context));
    }

    Connections {
        target: root.chat
        function onAdded(kind, text) {
            entries.append({kind: kind, message: text});
            Qt.callLater(list.positionViewAtEnd);
        }
        function onChanged(index, text) {
            // Keep following the text, unless the user has scrolled up to read.
            const following = list.atYEnd;
            entries.setProperty(index, "message", text);
            if (following)
                Qt.callLater(list.positionViewAtEnd);
        }
        function onCleared() {
            entries.clear();
            input.forceActiveFocus();
        }
    }

    Controls.ScrollView {
        Layout.fillWidth: true
        Layout.fillHeight: true
        Controls.ScrollBar.horizontal.policy: Controls.ScrollBar.AlwaysOff

        ListView {
            id: list
            Accessible.name: "Conversation"
            model: ListModel { id: entries }
            spacing: Kirigami.Units.largeSpacing
            topMargin: Kirigami.Units.largeSpacing
            bottomMargin: Kirigami.Units.largeSpacing
            // Keeps the height known, so that the end is really the end.
            cacheBuffer: 100000
            clip: true

            delegate: Item {
                id: entry
                required property string kind
                required property string message
                readonly property bool mine: kind === "user"

                width: ListView.view.width
                height: text.height

                Rectangle {
                    visible: entry.mine
                    anchors.fill: text
                    radius: Kirigami.Units.cornerRadius
                    color: Kirigami.ColorUtils.linearInterpolation(
                        Kirigami.Theme.backgroundColor, Kirigami.Theme.highlightColor, 0.25)
                }
                Kirigami.SelectableLabel {
                    id: text
                    readonly property real room: entry.width - Kirigami.Units.largeSpacing * 2
                    x: entry.mine ? entry.width - width - Kirigami.Units.largeSpacing : Kirigami.Units.largeSpacing
                    width: entry.mine ? Math.min(implicitWidth, room * 0.85) : room
                    padding: entry.mine ? Kirigami.Units.largeSpacing : 0
                    text: entry.message
                    textFormat: entry.kind === "assistant" ? TextEdit.MarkdownText : TextEdit.PlainText
                    wrapMode: TextEdit.Wrap
                    font: entry.kind === "tool" ? Kirigami.Theme.smallFont : Kirigami.Theme.defaultFont
                    color: entry.kind === "error" ? Kirigami.Theme.negativeTextColor
                         : entry.kind === "tool" ? Kirigami.Theme.disabledTextColor : Kirigami.Theme.textColor
                    onLinkActivated: link => Qt.openUrlExternally(link)
                }
            }

            Kirigami.PlaceholderMessage {
                anchors.centerIn: parent
                width: parent.width - Kirigami.Units.gridUnit * 4
                visible: entries.count === 0
                icon.name: "org.dutchsoftware.cadchat"
                text: "What do you want to print?"
                explanation: "Describe the object and its measurements. Claude makes the model and shows it here."
            }
        }
    }

    RowLayout {
        visible: root.chat.busy && root.chat.request === ""
        Layout.margins: Kirigami.Units.largeSpacing
        Controls.BusyIndicator {
            implicitWidth: Kirigami.Units.iconSizes.smallMedium
            implicitHeight: implicitWidth
        }
        Controls.Label {
            text: "Claude is working…"
        }
    }

    Loader {
        active: root.chat.request !== ""
        visible: active
        Layout.fillWidth: true
        Layout.margins: Kirigami.Units.largeSpacing
        sourceComponent: RequestCard {
            chat: root.chat
        }
    }

    Kirigami.Separator {
        Layout.fillWidth: true
    }

    ColumnLayout {
        Layout.margins: Kirigami.Units.smallSpacing

        Controls.ScrollView {
            Layout.fillWidth: true
            Layout.maximumHeight: Kirigami.Units.gridUnit * 10

            Controls.TextArea {
                id: input
                Accessible.name: "Message"
                focus: true
                placeholderText: "Message Claude… (Shift+Enter for a new line)"
                wrapMode: TextEdit.Wrap
                Keys.onPressed: event => {
                    const enter = event.key === Qt.Key_Return || event.key === Qt.Key_Enter;
                    if (enter && !(event.modifiers & Qt.ShiftModifier)) {
                        event.accepted = true;
                        root.send();
                    }
                }
            }
        }
        RowLayout {
            Controls.ComboBox {
                id: modelPicker
                readonly property string chosen: root.chat.model

                Accessible.name: "Claude model"
                // For screen readers: Qt gives these no press action itself.
                Accessible.onPressAction: popup.open()
                flat: true
                // Only between messages: Claude can't change halfway through an answer.
                enabled: count > 0 && !root.chat.busy
                model: root.chat.models === "" ? [] : JSON.parse(root.chat.models)
                textRole: "name"
                valueRole: "value"
                implicitContentWidthPolicy: Controls.ComboBox.WidestText
                popup.width: Kirigami.Units.gridUnit * 20
                delegate: Controls.ItemDelegate {
                    required property var modelData
                    required property int index
                    width: ListView.view.width
                    text: modelData.name
                    Accessible.onPressAction: click()
                    highlighted: modelPicker.highlightedIndex === index
                    contentItem: Kirigami.TitleSubtitle {
                        title: modelData.name
                        subtitle: modelData.description
                        selected: highlighted
                    }
                }
                function select() {
                    currentIndex = indexOfValue(chosen);
                }
                onChosenChanged: select()
                onModelChanged: Qt.callLater(select)
                onActivated: root.chat.chooseModel(currentValue)
            }
            Item {
                Layout.fillWidth: true
            }
            Controls.Button {
                text: root.chat.busy ? "Stop" : "Send"
                icon.name: root.chat.busy ? "media-playback-stop" : "document-send"
                enabled: root.chat.busy || input.text.trim() !== ""
                onClicked: root.chat.busy ? root.chat.stop() : root.send()
            }
        }
    }
}
