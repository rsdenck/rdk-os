import QtQuick 2.15
import QtQuick.Layouts 1.15

Rectangle {
    id: dock
    radius: 20
    color: "#66101218" // vidro fumê
    border.color: "#33F3F7FC"
    border.width: 1

    property string activeItem: "launcher"
    signal itemActivated(string name)

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 12
        spacing: 14

        LauncherIcon {
            Layout.alignment: Qt.AlignHCenter
            active: dock.activeItem === "launcher"
            onActivated: dock.itemActivated("launcher")
        }

        Repeater {
            model: ["files", "settings", "ai"]
            delegate: Rectangle {
                Layout.alignment: Qt.AlignHCenter
                width: 48; height: 48; radius: 12
                color: dock.activeItem === modelData ? "#22FF6A00" : "#22000000"
                border.color: dock.activeItem === modelData ? "#FF6A00" : "#33F3F7FC"
                border.width: 1
                Text {
                    anchors.centerIn: parent
                    text: modelData === "files" ? "F" : (modelData === "settings" ? "S" : "A")
                    color: "#F3F7FC"
                    font.pixelSize: 16
                }
                MouseArea {
                    anchors.fill: parent
                    hoverEnabled: true
                    onEntered: dock.itemActivated(modelData)
                    onClicked: dock.itemActivated(modelData)
                }
                Keys.onReturnPressed: dock.itemActivated(modelData)
                activeFocusOnTab: true
            }
        }
        Item { Layout.fillHeight: true }
    }
}
