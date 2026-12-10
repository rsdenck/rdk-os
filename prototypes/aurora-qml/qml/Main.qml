import QtQuick 2.15
import QtQuick.Controls 2.15
import QtQuick.Layouts 1.15

ApplicationWindow {
    id: root
    width: 1280
    height: 720
    visible: true
    color: "#0B0B0D"
    title: "RDK Aurora"

    property var bridge: (typeof auroraBridge !== "undefined") ? auroraBridge : null

    readonly property string activeDockItem: bridge ? bridge.activeDockItem : "launcher"
    readonly property string autonomousState: bridge ? bridge.autonomousState : "Repouso"
    readonly property string serviceStatus: bridge ? bridge.serviceStatus : "Unknown"
    readonly property string serviceMessage: bridge ? bridge.serviceMessage : "Modo local (sem bridge)"
    readonly property bool reducedMotion: bridge ? bridge.reducedMotion : false
    readonly property bool bootOk: bridge ? bridge.bootOk : false
    readonly property string kernelMessage: bridge ? bridge.kernelMessage : "Kernel não conectado"
    readonly property int ipcPingCount: bridge ? bridge.ipcPingCount : 0
    readonly property int ipcRecvCount: bridge ? bridge.ipcRecvCount : 0

    // Fundo
    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            GradientStop { position: 0.0; color: "#0B0B0D" }
            GradientStop { position: 1.0; color: "#16213E" }
        }
    }

    AuroraWallpaper {
        anchors.fill: parent
        reducedMotion: root.reducedMotion
        z: 0
    }

    // Barra superior
    Rectangle {
        id: topBar
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        height: 28
        color: "#1A1A1A"
        border.color: "#77FFFFFF"
        border.width: 1
        Text {
            anchors.verticalCenter: parent.verticalCenter
            anchors.left: parent.left
            anchors.leftMargin: 12
            text: "RDK OS • Aurora"
            color: "#F3F7FC"
            font.pixelSize: 12
        }
        Text {
            anchors.verticalCenter: parent.verticalCenter
            anchors.right: parent.right
            anchors.rightMargin: 12
            text: bridge ? (root.bootOk ? "Kernel: OK" : "Kernel: aguardando") : "Kernel: local"
            color: root.bootOk ? "#8EE6A0" : "#C9A86A"
            font.pixelSize: 12
        }
    }

    // Conteúdo principal
    RowLayout {
        anchors.top: topBar.bottom
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: dock.top
        anchors.margins: 16
        spacing: 16

        // Área de visão geral
        Rectangle {
            Layout.fillWidth: true
            Layout.fillHeight: true
            radius: 12
            color: "#16213E"
            border.color: "#77FFFFFF"
            border.width: 1

            Column {
                anchors.fill: parent
                anchors.margins: 20
                spacing: 10
                Text { text: "Visão Geral"; color: "#F3F7FC"; font.pixelSize: 24; font.weight: Font.DemiBold }
                Text { text: "Sistema gráfico RDK Aurora conectado às camadas Rust."; color: "#AAB4C0"; font.pixelSize: 13; wrapMode: Text.Wrap; width: parent.width }
                Rectangle { width: parent.width; height: 1; color: "#33FFFFFF" }
                Text { text: "Boot: " + (root.bootOk ? "OK" : "Aguardando/Falha"); color: root.bootOk ? "#8EE6A0" : "#F2C97D"; font.pixelSize: 14 }
                Text { text: "Mensagem: " + root.kernelMessage; color: "#C9D3DD"; font.pixelSize: 13; wrapMode: Text.Wrap; width: parent.width }
                Text { text: "IPC: ping=" + root.ipcPingCount + " recv=" + root.ipcRecvCount; color: "#C9D3DD"; font.pixelSize: 13 }
                Text { text: "Serviço: " + root.serviceStatus; color: "#C9D3DD"; font.pixelSize: 13 }
                Text { text: root.serviceMessage; color: "#99A6B3"; font.pixelSize: 12; wrapMode: Text.Wrap; width: parent.width }
            }
        }

        // Painel MOUS
        MousPanel {
            Layout.preferredWidth: 420
            Layout.fillHeight: true
            stateName: root.autonomousState
            serviceStatus: root.serviceStatus
            serviceMessage: root.serviceMessage
            reducedMotion: root.reducedMotion
            onCheckServices: { if (bridge) bridge.checkServices() }
        }
    }

    Dock {
        id: dock
        anchors.bottom: parent.bottom
        anchors.bottomMargin: 16
        anchors.horizontalCenter: parent.horizontalCenter
        activeItem: root.activeDockItem
        onItemActivated: (name) => {
            if (bridge) bridge.sendCommand(JSON.stringify({"FocusDockItem": name}))
        }
    }
}
