import QtQuick 2.15
import QtQuick.Controls 2.15
import QtQuick.Layouts 1.15
import SddmComponents 2.0

Rectangle {
    id: root
    width: Screen.width
    height: Screen.height
    color: "#000005"

    property int sessionIndex: sessionModel.lastIndex

    // Background
    Image {
        anchors.fill: parent
        source: "background.svg"
        fillMode: Image.PreserveAspectCrop
    }

    // Centre login card
    Rectangle {
        id: card
        anchors.centerIn: parent
        width: 360
        height: 500
        radius: 20
        color: Qt.rgba(0.03, 0.05, 0.14, 0.88)
        border.color: Qt.rgba(0.18, 0.44, 1.0, 0.28)
        border.width: 1

        // Top edge highlight
        Rectangle {
            anchors.top: parent.top
            anchors.horizontalCenter: parent.horizontalCenter
            width: parent.width * 0.55
            height: 1
            color: Qt.rgba(0.18, 0.60, 1.0, 0.45)
            radius: 1
        }

        ColumnLayout {
            anchors.centerIn: parent
            spacing: 18
            width: parent.width - 56

            // ── ARKON knight emblem ──
            Image {
                Layout.alignment: Qt.AlignHCenter
                source: "arkon-knight.png"
                width: 96
                height: 96
                fillMode: Image.PreserveAspectFit
                smooth: true
                antialiasing: true
            }

            // ── ARKON wordmark ──
            Text {
                Layout.alignment: Qt.AlignHCenter
                text: "ARKON"
                font.family: "SF Pro Display, Helvetica Neue, Arial"
                font.pixelSize: 30
                font.weight: Font.Bold
                font.letterSpacing: 10
                color: "#5aaaff"
                style: Text.Outline
                styleColor: Qt.rgba(0.10, 0.38, 1.0, 0.25)
            }

            // ── User avatar ──
            Rectangle {
                Layout.alignment: Qt.AlignHCenter
                width: 68
                height: 68
                radius: 34
                color: Qt.rgba(0.14, 0.34, 1.0, 0.18)
                border.color: Qt.rgba(0.18, 0.50, 1.0, 0.45)
                border.width: 1.5

                Text {
                    anchors.centerIn: parent
                    text: {
                        var u = userModel.lastUser || "arkon"
                        return u.length > 0 ? u[0].toUpperCase() : "A"
                    }
                    font.pixelSize: 30
                    font.weight: Font.Medium
                    color: "#6aaeff"
                }
            }

            // ── Username ──
            Text {
                Layout.alignment: Qt.AlignHCenter
                text: userModel.lastUser || "arkon"
                font.pixelSize: 14
                font.weight: Font.Medium
                color: "#b0c8e8"
                font.letterSpacing: 1.5
            }

            // ── Enter button (no password) ──
            Rectangle {
                Layout.fillWidth: true
                height: 44
                radius: 10
                color: loginArea.containsMouse
                       ? Qt.rgba(0.24, 0.56, 1.0, 0.98)
                       : Qt.rgba(0.18, 0.46, 1.0, 0.88)
                Behavior on color { ColorAnimation { duration: 150 } }

                Rectangle {
                    anchors.top: parent.top
                    anchors.horizontalCenter: parent.horizontalCenter
                    width: parent.width * 0.6
                    height: 1
                    color: Qt.rgba(1, 1, 1, 0.20)
                    radius: 1
                }

                Text {
                    anchors.centerIn: parent
                    text: "Enter"
                    font.pixelSize: 14
                    font.weight: Font.SemiBold
                    color: "white"
                    font.letterSpacing: 1.0
                }

                MouseArea {
                    id: loginArea
                    anchors.fill: parent
                    hoverEnabled: true
                    onClicked: sddm.login(userModel.lastUser || "arkon", "arkon", root.sessionIndex)
                }
            }

            // ── Error message ──
            Text {
                id: message
                Layout.alignment: Qt.AlignHCenter
                text: ""
                font.pixelSize: 12
                color: "#ff7070"
                visible: text.length > 0
            }
        }
    }

    // ── Clock ──
    Text {
        anchors.bottom: parent.bottom
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottomMargin: 28
        text: Qt.formatDateTime(new Date(), "dddd, MMMM d  ·  hh:mm AP")
        font.pixelSize: 12
        color: Qt.rgba(1, 1, 1, 0.30)
        font.letterSpacing: 0.5
    }

    // ── ARKON build label (bottom-right) ──
    Text {
        anchors.bottom: parent.bottom
        anchors.right: parent.right
        anchors.bottomMargin: 28
        anchors.rightMargin: 32
        text: "ARKON OS"
        font.pixelSize: 11
        color: Qt.rgba(0.18, 0.56, 1.0, 0.30)
        font.letterSpacing: 2.5
        font.weight: Font.Medium
    }

    Connections {
        target: sddm
        function onLoginFailed() {
            message.text = "Login failed — click Enter to retry"
        }
    }

    Component.onCompleted: sddm.login(userModel.lastUser || "arkon", "arkon", root.sessionIndex)
}
