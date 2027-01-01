import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.dutchsoftware.cadchat

/// What Claude is waiting for: permission to do something, or answers to questions.
Kirigami.AbstractCard {
    id: root

    required property Chat chat
    // Empty for a moment when the request has been answered.
    readonly property var request: chat.request === "" ? ({}) : JSON.parse(chat.request)
    readonly property var questions: request.questions ?? []
    readonly property bool asks: questions.length > 0

    function answers() {
        const result = {};
        for (let i = 0; i < questions.length; i++)
            result[questions[i].question] = forms.itemAt(i)?.answer ?? "";
        return result;
    }

    contentItem: ColumnLayout {
        Kirigami.Heading {
            level: 4
            text: root.asks ? "Claude has a question" : "Allow this?"
        }

        // Permission
        Controls.Label {
            visible: !root.asks
            Layout.fillWidth: true
            text: root.request.title ?? ""
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
        }
        Controls.ScrollView {
            visible: !root.asks
            Layout.fillWidth: true
            Layout.maximumHeight: Kirigami.Units.gridUnit * 10
            Controls.TextArea {
                Accessible.name: "Details"
                readOnly: true
                text: root.request.details ?? ""
                textFormat: TextEdit.PlainText
                wrapMode: TextEdit.Wrap
                font: Kirigami.Theme.fixedWidthFont
            }
        }

        // Questions
        Controls.ScrollView {
            id: scroll
            visible: root.asks
            Layout.fillWidth: true
            Layout.maximumHeight: Kirigami.Units.gridUnit * 22
            contentWidth: availableWidth

            ColumnLayout {
                width: scroll.availableWidth
                spacing: Kirigami.Units.largeSpacing

                Repeater {
                    id: forms
                    model: root.questions
                    delegate: ColumnLayout {
                        id: form
                        required property var modelData
                        property var chosen: []
                        readonly property string answer: {
                            const own = other.text.trim();
                            return (own === "" ? chosen : chosen.concat(own)).join(", ");
                        }

                        function choose(label, on) {
                            const rest = modelData.multiSelect ? chosen.filter(c => c !== label) : [];
                            chosen = on ? rest.concat(label) : rest;
                            if (on && !modelData.multiSelect)
                                other.clear();
                        }

                        Layout.fillWidth: true
                        Controls.Label {
                            Layout.fillWidth: true
                            text: form.modelData.question
                            textFormat: Text.PlainText
                            font.bold: true
                            wrapMode: Text.Wrap
                        }
                        Repeater {
                            model: form.modelData.options
                            delegate: Controls.CheckDelegate {
                                id: option
                                required property var modelData
                                Layout.fillWidth: true
                                text: modelData.label
                                checked: form.chosen.includes(modelData.label)
                                contentItem: ColumnLayout {
                                    spacing: 0
                                    Controls.Label {
                                        Layout.fillWidth: true
                                        text: option.modelData.label
                                        textFormat: Text.PlainText
                                        wrapMode: Text.Wrap
                                    }
                                    Controls.Label {
                                        Layout.fillWidth: true
                                        visible: text !== ""
                                        text: option.modelData.description ?? ""
                                        textFormat: Text.PlainText
                                        font: Kirigami.Theme.smallFont
                                        opacity: 0.7
                                        wrapMode: Text.Wrap
                                    }
                                }
                                onClicked: {
                                    form.choose(modelData.label, !form.chosen.includes(modelData.label));
                                    checked = Qt.binding(() => form.chosen.includes(modelData.label));
                                }
                            }
                        }
                        Controls.TextField {
                            id: other
                            Accessible.name: "Other answer"
                            Layout.fillWidth: true
                            placeholderText: "Something else…"
                            onTextEdited: if (!form.modelData.multiSelect) form.chosen = []
                        }
                    }
                }
            }
        }

        RowLayout {
            Layout.alignment: Qt.AlignRight
            Controls.Button {
                visible: root.asks
                text: "Answer"
                icon.name: "dialog-ok"
                enabled: {
                    for (let i = 0; i < forms.count; i++)
                        if (!forms.itemAt(i)?.answer)
                            return false;
                    return true;
                }
                onClicked: root.chat.answer(JSON.stringify(root.answers()))
            }
            Controls.Button {
                visible: !root.asks
                text: "Allow"
                icon.name: "dialog-ok"
                onClicked: root.chat.decide(true, false)
            }
            Controls.Button {
                visible: !root.asks && root.request.canRemember === true
                text: "Always Allow"
                onClicked: root.chat.decide(true, true)
            }
            Controls.Button {
                visible: !root.asks
                text: "Decline"
                icon.name: "dialog-cancel"
                onClicked: root.chat.decide(false, false)
            }
        }
    }
}
