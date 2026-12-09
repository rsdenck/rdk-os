import QtQuick 2.15
import QtQuick.Controls 2.15
import QtQuick.Layouts 1.15

ApplicationWindow {
    id: root
    width: 1280
    height: 720
    visible: true
    color: "#0B0B0D"
    title: "RDK Aurora — Desktop"

    // auroraBridge é exposto pelo C++ (context property). Fallback para demo local.
    property var bridge: (typeof auroraBridge !== "undefined") ? auroraBridge : null

    // Estado local (fallback quando não há ponte)
    property string activeDockItem: bridge ? bridge.activeDockItem : "launcher"
    property string mousState: bridge ? bridge.autonomousState : "Repouso"
    property string serviceStatus: bridge ? bridge.serviceStatus : "Unknown"
    property string serviceMessage: bridge ? bridge.serviceMessage : "Aguardando verificação."
    property bool reducedMotion: false

    // ========================================================================
    // BARRA SUPERIOR FINA (topo)
    // ========================================================================
    Rectangle {
        id: barraSuperior
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        height: 40
        color: "#1A1A2E"
        border.color: "#77FFFFFF"
        border.width: 1

        Text {
            anchors.left: parent.left
            anchors.verticalCenter: parent.verticalCenter
            anchors.leftMargin: 16
            text: "RDK OS · Aurora Desktop"
            color: "#F3F7FC"
            font.pixelSize: 16
            font.weight: Font.DemiBold
        }

        Text {
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            anchors.rightMargin: 16
            text: "Host · 1280×720 · Qt6"
            color: "#AAB4C0"
            font.pixelSize: 12
        }
    }

    // ========================================================================
    // FUNDO DA ÁREA DE TRABALHO (grafite, faixa ampla acima do dock)
    // ========================================================================
    Rectangle {
        id: fundoAreaTrabalho
        anchors.top: barraSuperior.bottom
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: dockSuperior.top
        color: "#0B0B0D"

        // Fundo de ondas (metade inferior, acima do dock)
        Rectangle {
            id: ondaFundo1
            x: 60
            y: parent.height - 140
            width: parent.width - 120
            height: 40
            color: "#14181E"
            radius: 20
        }
        Rectangle {
            id: ondaFundo2
            x: 90
            y: parent.height - 120
            width: parent.width - 180
            height: 30
            color: "#111520"
            radius: 15
        }
        Rectangle {
            id: ondaFundo3
            x: 110
            y: parent.height - 100
            width: parent.width - 220
            height: 20
            color: "#0E1118"
            radius: 10
        }
    }

    // ========================================================================
    // LINHA PRATEADA FINA abaixo da barra superior
    // ========================================================================
    Rectangle {
        anchors.top: barraSuperior.bottom
        anchors.left: parent.left
        anchors.right: parent.right
        height: 1
        color: "#44FFFFFF"
    }

    // ========================================================================
    // ÁREA PRINCIPAL: Visão geral (esquerda ~49%) + MOUS (direita ~22%)
    // Topo das janelas próximo de 21% da altura (~151px em 720)
    // ========================================================================
    RowLayout {
        id: areaPrincipal
        anchors.top: barraSuperior.bottom
        anchors.topMargin: 20
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: dockSuperior.top
        anchors.bottomMargin: 20
        anchors.leftMargin: 24
        anchors.rightMargin: 24
        spacing: 24

        // ---- VISÃO GERAL (esquerda, ~49% da largura) ----
        Rectangle {
            id: visaoGeral
            Layout.preferredWidth: 627   // ~49% de 1280
            Layout.preferredHeight: 430
            Layout.alignment: Qt.AlignTop
            color: "#1A1A2E"
            border.color: "#44F3F7FC"
            border.width: 1
            radius: 16
            clip: true

            RowLayout {
                anchors.fill: parent
                anchors.margins: 20
                spacing: 16

                // Símbolo circular oficial do launcher (à esquerda dentro da Visão Geral)
                Item {
                    Layout.preferredWidth: 100
                    Layout.preferredHeight: 100
                    LauncherIcon {
                        id: visaoLauncher
                        active: root.activeDockItem === "launcher"
                        reducedMotion: root.reducedMotion
                        onActivated: {
                            if (root.bridge) root.bridge.sendCommand(JSON.stringify({"FocusDockItem": "launcher"}))
                            root.activeDockItem = "launcher"
                        }
                    }
                }

                ColumnLayout {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    spacing: 12

                    Text {
                        text: "Visão geral"
                        color: "#F3F7FC"
                        font.pixelSize: 20
                        font.weight: Font.DemiBold
                    }

                    Text {
                        text: "Serviços e estado da sessão RDK OS."
                        color: "#AAB4C0"
                        font.pixelSize: 13
                        wrapMode: Text.WordWrap
                        Layout.fillWidth: true
                    }

                    Rectangle {
                        Layout.fillWidth: true
                        Layout.preferredHeight: 1
                        color: "#33F3F7FC"
                    }

                    Text {
                        text: "Estado MOUS: " + root.mousState
                        color: "#F3F7FC"
                        font.pixelSize: 14
                    }
                    Text {
                        text: "Serviços: " + root.serviceStatus
                        color: root.serviceStatus === "Ok" ? "#8EE6A0" : (root.serviceStatus === "Checking" ? "#FFCC66" : "#F3F7FC")
                        font.pixelSize: 14
                    }
                    Text {
                        text: root.serviceMessage
                        color: "#C9D3DD"
                        font.pixelSize: 13
                        wrapMode: Text.WordWrap
                        Layout.fillWidth: true
                    }

                    Item { Layout.fillHeight: true }
                }
            }
        }

        // ---- MOUS (direita, ~22% da largura) ----
        Rectangle {
            id: painelMOUS
            Layout.preferredWidth: 282   // ~22% de 1280
            Layout.preferredHeight: 300
            Layout.alignment: Qt.AlignTop
            color: "#1A1A2E"
            border.color: "#44A99BFF"
            border.width: 1
            radius: 16
            clip: true

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 18
                spacing: 14

                // Símbolo circular MOUS no topo do painel
                Item {
                    Layout.preferredWidth: 96
                    Layout.preferredHeight: 96
                    LauncherIcon {
                        id: mousLauncher
                        active: root.activeDockItem === "mous"
                        reducedMotion: root.reducedMotion
                        onActivated: {
                            if (root.bridge) root.bridge.sendCommand(JSON.stringify({"FocusDockItem": "mous"}))
                            root.activeDockItem = "mous"
                        }
                    }
                }

                Text {
                    text: "MOUS"
                    color: "#A99BFF"
                    font.pixelSize: 18
                    font.weight: Font.DemiBold
                }

                Text {
                    text: "Painel de controle autônomo"
                    color: "#AAB4C0"
                    font.pixelSize: 12
                    wrapMode: Text.WordWrap
                }

                Rectangle {
                    Layout.fillWidth: true
                    Layout.preferredHeight: 1
                    color: "#33A99BFF"
                }

                Text {
                    text: "Estado: " + root.mousState
                    color: "#F3F7FC"
                    font.pixelSize: 13
                }
                Text {
                    text: "Controle de voz: Indisponível (serviço pendente)"
                    color: "#C9D3DD"
                    font.pixelSize: 12
                }

                Item { Layout.fillHeight: true }

                Button {
                    Layout.fillWidth: true
                    text: "Verificar serviços"
                    background: Rectangle {
                        color: "#FF6A00"
                        radius: 8
                        border.color: "#FF6A00"
                        border.width: 1
                    }
                    onClicked: {
                        if (root.bridge) {
                            root.serviceStatus = "Checking"
                            root.serviceMessage = "Verificando serviços..."
                            root.bridge.checkServices()
                        } else {
                            console.log("ERROR:no_bridge")
                        }
                    }
                }
            }
        }
    }

    // ========================================================================
    // DOCK INFERIOR CENTRALIZADO (ícones próprios, vidro fumê)
    // ========================================================================
    Rectangle {
        id: dockSuperior
        anchors.bottom: parent.bottom
        anchors.bottomMargin: 24
        anchors.horizontalCenter: parent.horizontalCenter
        width: 340
        height: 88
        color: "#66101218"          // vidro fumê
        border.color: "#33F3F7FC"
        border.width: 1
        radius: 24

        RowLayout {
            anchors.fill: parent
            anchors.margins: 14
            spacing: 16

            LauncherIcon {
                id: dockLauncher
                Layout.preferredWidth: 60
                Layout.preferredHeight: 60
                active: root.activeDockItem === "launcher"
                reducedMotion: root.reducedMotion
                onActivated: {
                    root.activeDockItem = "launcher"
                    if (root.bridge) root.bridge.sendCommand(JSON.stringify({"FocusDockItem": "launcher"}))
                }
            }

            LauncherIcon {
                id: dockFiles
                Layout.preferredWidth: 60
                Layout.preferredHeight: 60
                active: root.activeDockItem === "files"
                reducedMotion: root.reducedMotion
                onActivated: {
                    root.activeDockItem = "files"
                    if (root.bridge) root.bridge.sendCommand(JSON.stringify({"FocusDockItem": "files"}))
                }
            }

            LauncherIcon {
                id: dockSettings
                Layout.preferredWidth: 60
                Layout.preferredHeight: 60
                active: root.activeDockItem === "settings"
                reducedMotion: root.reducedMotion
                onActivated: {
                    root.activeDockItem = "settings"
                    if (root.bridge) root.bridge.sendCommand(JSON.stringify({"FocusDockItem": "settings"}))
                }
            }

            LauncherIcon {
                id: dockMous
                Layout.preferredWidth: 60
                Layout.preferredHeight: 60
                active: root.activeDockItem === "mous"
                reducedMotion: root.reducedMotion
                onActivated: {
                    root.activeDockItem = "mous"
                    if (root.bridge) root.bridge.sendCommand(JSON.stringify({"FocusDockItem": "mous"}))
                }
            }

            Item { Layout.fillWidth: true }
        }
    }

    // ========================================================================
    // DETALHES DE DIAGNÓSTICO (mensagens sobre Qt/Rust/VNC/ponte movidas aqui)
    // ========================================================================
    Rectangle {
        id: diagnostico
        anchors.bottom: parent.bottom
        anchors.bottomMargin: 130
        anchors.left: parent.left
        anchors.right: parent.right
        height: 60
        color: "#00000000"  // transparente
        clip: false

        Text {
            anchors.left: parent.left
            anchors.verticalCenter: parent.verticalCenter
            anchors.leftMargin: 16
            width: parent.width - 32
            color: "#556B7A"
            font.pixelSize: 10
            wrapMode: Text.WordWrap
            text: root.bridge
                ? "Origem: Rust via ponte auroraBridge · " + root.serviceMessage
                : "Diagnóstico: auroraBridge ausente · UI não cai em demo silencioso · Fonte: demo local"
        }
    }
}