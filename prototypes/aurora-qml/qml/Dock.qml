import QtQuick 2.15
import QtQuick.Layouts 1.15

Rectangle {
    id: dock
    radius: 24
    color: "#66101218"          // vidro fumê
    border.color: "#33F3F7FC"
    border.width: 1

    property string activeItem: "launcher"
    signal itemActivated(string name)

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 14
        spacing: 16

        // Ícone próprio: símbolo circular oficial (launcher)
        LauncherIcon {
            id: dockLauncherIcon
            Layout.preferredWidth: 60
            Layout.preferredHeight: 60
            active: dock.activeItem === "launcher"
            onActivated: dock.itemActivated("launcher")
        }

        // Ícone próprio: arquivos
        LauncherIcon {
            id: dockFilesIcon
            Layout.preferredWidth: 60
            Layout.preferredHeight: 60
            active: dock.activeItem === "files"
            symbolKind: "files"
            onActivated: dock.itemActivated("files")
        }

        // Ícone próprio: configurações
        LauncherIcon {
            id: dockSettingsIcon
            Layout.preferredWidth: 60
            Layout.preferredHeight: 60
            active: dock.activeItem === "settings"
            symbolKind: "settings"
            onActivated: dock.itemActivated("settings")
        }

        // Ícone próprio: MOUS
        LauncherIcon {
            id: dockMousIcon
            Layout.preferredWidth: 60
            Layout.preferredHeight: 60
            active: dock.activeItem === "mous"
            symbolKind: "mous"
            onActivated: dock.itemActivated("mous")
        }

        Item { Layout.fillHeight: true }
    }
}