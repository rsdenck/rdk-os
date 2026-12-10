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
    readonly property bool wallpaperReady: wallpaper.status === Image.Ready
    readonly property bool mousVisible: orb.visible
    readonly property string voiceTopic: bridge ? bridge.mousPanel : "None"
    readonly property bool voicePinned: bridge ? bridge.mousPinnedRight : false
    readonly property rect voiceOrbBounds: Qt.rect(orb.x, orb.y, orb.width, orb.height)
    readonly property rect voicePanelBounds: Qt.rect(topicPanel.x, topicPanel.y, topicPanel.width, topicPanel.height)
    readonly property bool voicePanelVisible: topicPanel.visible
    readonly property real voiceBottom: dock.y
    readonly property real voiceWidth: contentItem.width
    readonly property int voiceMargin: 24
    property bool overviewOpen: true
    property string maximizedPanel: ""

    function networkText(status) {
        if (status === "Ipv4Configured") return "IPv4 configurado por DHCP"
        if (status === "VirtioReady") return "VirtIO ativo · sem concessão IPv4"
        return "Sem dados de rede"
    }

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
        id: wallpaper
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
        x: topicPanel.visible ? root.voiceMargin : (parent.width - width) / 2
        width: topicPanel.visible ? Math.min(560, (topicPanel.x - 48) * 0.67)
            : root.maximizedPanel ? parent.width - 48 : Math.min(980, parent.width - 48)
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
                value: root.networkText(status)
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

    Rectangle {
        id: topicPanel
        z: 60
        width: Math.max(220, Math.min(360, parent.width * 0.31))
        height: 152
        x: parent.width - width - root.voiceMargin
        y: Math.max(root.voiceMargin, (dock.y - height) / 2)
        visible: root.voiceTopic !== "None"
        radius: 14
        color: "#F51A1F2C"
        border.color: "#727B99"

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: 16
            spacing: 10

            Label {
                text: root.voiceTopic === "Performance" ? "Monitor do sistema" : "Rede do convidado"
                color: "#F3F7FC"
                font.pixelSize: 17
                font.weight: Font.DemiBold
            }

            StatusRow {
                visible: root.voiceTopic === "Performance"
                label: "CPU"
                value: "Sem medição"
            }

            StatusRow {
                visible: root.voiceTopic === "Performance"
                label: "Memória"
                value: "Sem medição"
            }

            Label {
                visible: root.voiceTopic === "Network"
                Layout.fillWidth: true
                text: root.networkText(root.bridge ? root.bridge.mousNetworkStatus : "Unknown")
                color: "#C9D3DD"
                wrapMode: Text.Wrap
            }

            Item { Layout.fillHeight: true }
        }
    }

    MousOrb {
        id: orb
        readonly property real idealSize: Math.min(root.width, root.height) * 0.40
        readonly property real spaceLeftOfPanel: topicPanel.x - (root.overviewOpen
            ? desktopArea.x + desktopArea.width : root.voiceMargin) - 2 * root.voiceMargin
        readonly property real spaceBelowPanel: dock.y - topicPanel.y - topicPanel.height - 2 * root.voiceMargin
        readonly property real pinnedSize: Math.min(idealSize, Math.max(96, spaceBelowPanel))
        readonly property real centeredY: (dock.y - height) / 2

        z: 50
        width: root.voicePinned ? pinnedSize
            : topicPanel.visible ? Math.min(idealSize, Math.max(96, spaceLeftOfPanel)) : idealSize
        height: width
        x: root.voicePinned ? parent.width - width - root.voiceMargin
            : topicPanel.visible ? topicPanel.x - width - root.voiceMargin : (parent.width - width) / 2
        y: root.voicePinned ? dock.y - height - root.voiceMargin
            : topicPanel.visible ? Math.max(root.voiceMargin, topicPanel.y + (topicPanel.height - height) / 2)
            : centeredY
        voiceState: root.bridge ? root.bridge.mousState : "Repouso"
        inputLevel: root.bridge ? root.bridge.mousInputLevel : 0
        outputLevel: root.bridge ? root.bridge.mousOutputLevel : 0
        accessibleStatus: root.bridge ? root.bridge.mousDiagnostic : ""
        animate: !root.reducedMotion
        inclination: topicPanel.visible ? (root.voicePinned ? -1 : 1) : 0
        simple: GraphicsInfo.api === GraphicsInfo.Software
        visible: opacity > 0
        opacity: voiceState === "Repouso" ? 0 : 1
        scale: 0.94 + opacity * 0.06
        Behavior on opacity { NumberAnimation { duration: root.reducedMotion ? 0 : 180 } }
        Behavior on x {
            enabled: orb.visible && !root.reducedMotion
            NumberAnimation { duration: 420; easing.type: Easing.OutCubic }
        }
        Behavior on y {
            enabled: orb.visible && !root.reducedMotion
            NumberAnimation { duration: 420; easing.type: Easing.OutCubic }
        }
    }
}
