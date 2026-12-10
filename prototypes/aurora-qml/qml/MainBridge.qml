import QtQuick 2.15
import QtQuick.Controls 2.15
import QtQuick.Layouts 1.15

ApplicationWindow {
    id: root
    width: 1280
    height: 720
    minimumWidth: 800
    minimumHeight: 580
    visible: true
    color: "#0B0B0D"
    title: "RDK OS Aurora"

    readonly property var bridge: typeof auroraBridge !== "undefined" ? auroraBridge : null
    readonly property bool bootOk: bridge ? bridge.bootOk : false
    readonly property bool reducedMotion: bridge ? bridge.reducedMotion : false
    readonly property string serviceMessage: bridge ? bridge.serviceMessage : "ERRO: auroraBridge ausente"
    readonly property alias overviewBootText: bootRow.value
    readonly property alias overviewNetworkText: networkRow.value
    readonly property alias overviewIpcText: ipcRow.value
    readonly property alias serviceFocusTarget: serviceCheckButton
    readonly property alias overviewServiceText: serviceMessageLabel.text
    readonly property bool mousVisible: orb.visible
    property bool overviewOpen: true
    property string maximizedPanel: ""

    function checkServices() {
        if (bridge) {
            bridge.refreshKernelStatus()
            bridge.checkServices()
        }
    }

    function openPanel(panel) {
        if (maximizedPanel !== panel)
            maximizedPanel = ""
        overviewOpen = true
        if (bridge)
            bridge.sendCommand(JSON.stringify({"FocusDockItem": panel}))
    }

    component DesktopPanel: Pane {
        id: panel
        required property string panelName
        required property string panelTitle
        property color accent: "#FF6A00"
        default property alias body: panelBody.data
        signal dismissed()

        Layout.alignment: Qt.AlignTop
        Layout.preferredHeight: root.maximizedPanel === panelName ? desktopArea.height : Math.min(360, desktopArea.height)
        padding: 16
        background: Rectangle {
            radius: 14
            color: "#EA1A1F28"
            border.color: root.maximizedPanel === panel.panelName ? panel.accent : "#55647080"
        }

        contentItem: ColumnLayout {
            spacing: 12

            RowLayout {
                Layout.fillWidth: true

                Label {
                    Layout.fillWidth: true
                    text: panel.panelTitle
                    color: "#F3F7FC"
                    font.pixelSize: 16
                    font.weight: Font.DemiBold
                }

                AuroraButton {
                    text: "−"
                    Accessible.name: "Minimizar " + panel.panelTitle
                    onClicked: panel.dismissed()
                }

                AuroraButton {
                    readonly property bool maximized: root.maximizedPanel === panel.panelName
                    text: maximized ? "❐" : "□"
                    Accessible.name: (maximized ? "Restaurar " : "Maximizar ") + panel.panelTitle
                    onClicked: root.maximizedPanel = maximized ? "" : panel.panelName
                }

                AuroraButton {
                    text: "×"
                    Accessible.name: "Fechar " + panel.panelTitle
                    onClicked: panel.dismissed()
                }
            }

            Rectangle {
                Layout.fillWidth: true
                Layout.preferredHeight: 1
                color: "#44647080"
            }

            ColumnLayout {
                id: panelBody
                Layout.fillWidth: true
                Layout.fillHeight: true
                spacing: 14
            }
        }
    }

    component StatusRow: RowLayout {
        required property string label
        required property string value
        Layout.fillWidth: true

        Label {
            Layout.fillWidth: true
            text: parent.label
            color: "#F3F7FC"
            font.pixelSize: 14
        }

        Label {
            text: parent.value
            color: "#C9D3DD"
        }
    }

    AuroraWallpaper {
        reducedMotion: root.reducedMotion
    }

    header: ToolBar {
        implicitHeight: 38
        background: Rectangle { color: "#1A1F28" }
        Label {
            anchors.left: parent.left
            anchors.leftMargin: 16
            anchors.verticalCenter: parent.verticalCenter
            text: "RDK OS · Aurora"
            color: "#F3F7FC"
        }
    }

    RowLayout {
        id: desktopArea
        anchors.top: parent.top
        anchors.topMargin: 32
        anchors.bottom: dock.top
        anchors.bottomMargin: 24
        anchors.horizontalCenter: parent.horizontalCenter
        width: root.maximizedPanel ? parent.width - 48 : Math.min(980, parent.width - 48)
        spacing: 24

        DesktopPanel {
            panelName: "launcher"
            panelTitle: "Visão geral"
            visible: root.overviewOpen
            Layout.fillWidth: true
            onDismissed: {
                root.overviewOpen = false
                root.maximizedPanel = ""
            }

            StatusRow {
                id: bootRow
                label: "Sistema"
                value: root.bootOk ? "Boot confirmado" : "Boot sem confirmação"
            }

            StatusRow {
                id: ipcRow
                label: "IPC do convidado"
                value: root.bridge
                    ? "Ping: " + root.bridge.ipcPingCount + " · Recebidos: " + root.bridge.ipcRecvCount
                    : "Sem dados"
            }

            StatusRow {
                id: networkRow
                label: "Rede do convidado"
                readonly property string status: root.bridge ? root.bridge.networkStatus : "Unknown"
                value: status === "Ipv4Configured" ? "IPv4 configurado por DHCP"
                     : status === "VirtioReady" ? "VirtIO ativo · sem concessão IPv4"
                     : "Sem dados de rede"
            }

            Label {
                Layout.fillWidth: true
                text: root.bridge ? root.bridge.kernelMessage : root.serviceMessage
                color: "#AAB8CA"
                wrapMode: Text.Wrap
            }

            AuroraButton {
                id: serviceCheckButton
                Layout.fillWidth: true
                text: "Verificar serviços"
                selected: true
                enabled: !!root.bridge
                onClicked: root.checkServices()
            }

            Label {
                id: serviceMessageLabel
                Layout.fillWidth: true
                text: root.serviceMessage
                color: "#C9D3DD"
                wrapMode: Text.Wrap
            }

            Item { Layout.fillHeight: true }
        }
    }

    Rectangle {
        id: dock
        width: dockItems.implicitWidth + 24
        height: 72
        anchors.bottom: parent.bottom
        anchors.bottomMargin: 20
        anchors.horizontalCenter: parent.horizontalCenter
        radius: 26
        color: "#CC1A1F28"
        border.color: "#55647080"

        RowLayout {
            id: dockItems
            anchors.centerIn: parent
            spacing: 12

            LauncherIcon {
                Layout.preferredWidth: 48
                Layout.preferredHeight: 48
                active: root.overviewOpen
                reducedMotion: root.reducedMotion
                onActivated: root.openPanel("launcher")
            }


        }
    }

    function activateMous() {
        if (bridge)
            bridge.sendCommand('{"Mous":"Activate"}')
    }

    Shortcut {
        sequence: "Ctrl+Alt+M"
        autoRepeat: false
        onActivated: root.activateMous()
    }

    Shortcut {
        sequence: "Escape"
        enabled: orb.visible
        onActivated: root.bridge.sendCommand('{"Mous":"Cancel"}')
    }

    Timer {
        interval: 45
        repeat: true
        running: root.bridge && root.bridge.mousState !== "Repouso"
        onTriggered: root.bridge.sendCommand('{"Mous":"Tick"}')
    }

    MousOrb {
        id: orb
        anchors.centerIn: parent
        z: 50
        width: Math.min(root.width, root.height) * 0.46
        height: width
        voiceState: root.bridge ? root.bridge.mousState : "Repouso"
        inputLevel: root.bridge ? root.bridge.mousInputLevel : 0
        outputLevel: root.bridge ? root.bridge.mousOutputLevel : 0
        accessibleStatus: root.bridge ? root.bridge.mousDiagnostic : ""
        animate: !root.reducedMotion
        simple: GraphicsInfo.api === GraphicsInfo.Software
        visible: opacity > 0
        opacity: voiceState === "Repouso" ? 0 : 1
        scale: 0.94 + opacity * 0.06
        Behavior on opacity { NumberAnimation { duration: root.reducedMotion ? 0 : 180 } }
    }
}
