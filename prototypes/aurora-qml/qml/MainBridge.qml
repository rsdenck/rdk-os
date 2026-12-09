import QtQuick 2.15
import QtQuick.Controls 2.15
import QtQuick.Layouts 1.15

ApplicationWindow {
    id: root
    width: 1280
    height: 720
    visible: true
    color: "#0F141B"
    title: "RDK OS Aurora — Desktop"

    // auroraBridge é exposto pelo C++ (context property). Fallback para demo local.
    property var bridge: (typeof auroraBridge !== "undefined") ? auroraBridge : null

    // Estado local (fallback quando não há ponte)
    property string activeDockItem: bridge ? bridge.activeDockItem : "launcher"
    property string mousState: bridge ? bridge.autonomousState : "Repouso"
    property string serviceStatus: bridge ? bridge.serviceStatus : "Unknown"
    property string serviceMessage: bridge ? bridge.serviceMessage : "Aguardando verificação."
    property bool reducedMotion: false

    // Estados das janelas
    property bool visaoGeralMaximizada: false
    property bool visaoGeralMinimizada: false
    property bool mousMaximizada: false
    property bool mousMinimizada: false

    // ========================================================================
    // FUNDO ESCURO COM ONDAS FLUIDAS (branco-cinza + laranja DENCK)
    // ========================================================================
    Rectangle {
        id: fundo
        anchors.fill: parent
        color: "#0F141B"

        // Ondas brancas/cinzas (metade inferior)
        Rectangle {
            id: ondaBranca1
            x: 0
            y: parent.height - 300
            width: parent.width
            height: 300
            color: "#1A1F28"
            clip: true
        }

        Rectangle {
            id: ondaBranca2
            x: -150
            y: parent.height - 240
            width: parent.width + 300
            height: 240
            color: "#2A333F"
            clip: true
        }

        // Onda laranja DENCK (metade inferior, central)
        Rectangle {
            id: ondaLaranja
            x: 100
            y: parent.height - 180
            width: parent.width - 200
            height: 180
            color: "#FF6A00"
            opacity: 0.10
            clip: true
        }
    }

    // ========================================================================
    // BARRA SUPERIOR (números 1-4 esquerda + ícones sistema direita + hora)
    // ========================================================================
    Rectangle {
        id: barraSuperior
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        height: 40
        color: "#1A1F28"
        border.color: "#334455"
        border.width: 1

        RowLayout {
            anchors.fill: parent
            anchors.margins: 10
            spacing: 20

            // Números 1, 2, 3, 4 (à esquerda)
            Repeater {
                model: 4
                delegate: Rectangle {
                    width: 18; height: 18; radius: 9
                    color: modelData === 0 ? "#FF6A00" : "#334455"
                    border.color: "#FFFFFF"
                    border.width: 1
                    Text {
                        anchors.centerIn: parent
                        text: modelData + 1
                        color: "#FFFFFF"
                        font.pixelSize: 11
                        font.weight: Font.Bold
                    }
                }
            }

            Item { Layout.fillWidth: true }

            // Ícones sistema + hora (à direita)
            Row {
                spacing: 14
                Text { text: "📶"; color: "#AAB4C0"; font.pixelSize: 13 }
                Text { text: "📱"; color: "#AAB4C0"; font.pixelSize: 13 }
                Text { text: "🔊"; color: "#AAB4C0"; font.pixelSize: 13 }
                Text { text: "🔋"; color: "#AAB4C0"; font.pixelSize: 13 }
                Text {
                    text: "14:27"
                    color: "#F3F7FC"
                    font.pixelSize: 13
                    font.weight: Font.DemiBold
                }
            }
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
        color: "#334455"
    }

    // ========================================================================
    // ÁREA PRINCIPAL: Visão geral (esquerda ~49%) + MOUS (direita ~22%)
    // ========================================================================
    RowLayout {
        id: areaPrincipal
        anchors.top: barraSuperior.bottom
        anchors.topMargin: 30
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: dock.top
        anchors.bottomMargin: 30
        anchors.leftMargin: 40
        anchors.rightMargin: 40
        spacing: 40

        // ---- VISÃO GERAL (esquerda, ~49% da largura) ----
        Rectangle {
            id: visaoGeral
            visible: !visaoGeralMinimizada
            Layout.preferredWidth: visaoGeralMaximizada ? parent.width : 560
            Layout.preferredHeight: visaoGeralMaximizada ? parent.height - 170 : 400
            Layout.alignment: Qt.AlignTop
            color: "#1A1F28"
            border.color: visaoGeralMaximizada ? "#FF6A00" : "#445566"
            border.width: visaoGeralMaximizada ? 2 : 1
            radius: visaoGeralMaximizada ? 0 : 12
            clip: true

            // Barra de título da Visão Geral
            Rectangle {
                id: barraTituloVisao
                anchors.top: parent.top
                anchors.left: parent.left
                anchors.right: parent.right
                height: 32
                color: "#2A333F"
                RowLayout {
                    anchors.fill: parent
                    anchors.margins: 8
                    spacing: 8

                    Text {
                        text: "Visão geral"
                        color: "#F3F7FC"
                        font.pixelSize: 13
                        font.weight: Font.DemiBold
                        Layout.fillWidth: true
                    }

                    // Botão Minimizar
                    Rectangle {
                        id: btnMinVisao
                        width: 24; height: 24; radius: 12
                        color: "#334455"
                        Text {
                            anchors.centerIn: parent
                            text: "─"
                            color: "#F3F7FC"
                            font.pixelSize: 16
                            font.weight: Font.Bold
                        }
                        MouseArea {
                            anchors.fill: parent
                            onClicked: visaoGeralMinimizada = true
                        }
                    }

                    // Botão Maximizar/Restaurar
                    Rectangle {
                        id: btnMaxVisao
                        width: 24; height: 24; radius: 12
                        color: "#334455"
                        Text {
                            anchors.centerIn: parent
                            text: visaoGeralMaximizada ? "❐" : "□"
                            color: "#F3F7FC"
                            font.pixelSize: 14
                            font.weight: Font.Bold
                        }
                        MouseArea {
                            anchors.fill: parent
                            onClicked: visaoGeralMaximizada = !visaoGeralMaximizada
                        }
                    }

                    // Botão Fechar
                    Rectangle {
                        id: btnCloseVisao
                        width: 24; height: 24; radius: 12
                        color: "#FF4444"
                        Text {
                            anchors.centerIn: parent
                            text: "×"
                            color: "#FFFFFF"
                            font.pixelSize: 16
                            font.weight: Font.Bold
                        }
                        MouseArea {
                            anchors.fill: parent
                            onClicked: visaoGeralMinimizada = true
                        }
                    }
                }
            }

            ColumnLayout {
                anchors.top: barraTituloVisao.bottom
                anchors.fill: parent
                anchors.margins: 20
                spacing: 20

                // Título
                Text {
                    text: "Visão geral"
                    color: "#F3F7FC"
                    font.pixelSize: 20
                    font.weight: Font.DemiBold
                    visible: !visaoGeralMaximizada
                }

                // Linha separadora
                Rectangle {
                    Layout.fillWidth: true
                    Layout.preferredHeight: 1
                    color: "#334455"
                    visible: !visaoGeralMaximizada
                }

                // Item: Sistema
                Item {
                    Layout.fillWidth: true
                    Layout.preferredHeight: 50
                    RowLayout {
                        anchors.fill: parent
                        spacing: 16

                        Rectangle {
                            width: 30; height: 30; radius: 8
                            color: "#0F141B"
                            border.color: "#334455"
                            border.width: 1
                            Text {
                                anchors.centerIn: parent
                                text: "💻"
                                color: "#F3F7FC"
                                font.pixelSize: 16
                            }
                        }

                        Text {
                            text: "Sistema"
                            color: "#F3F7FC"
                            font.pixelSize: 15
                            font.weight: Font.Medium
                            Layout.fillWidth: true
                        }

                        Text {
                            text: "RDK OS Aurora 1.0"
                            color: "#AAB4C0"
                            font.pixelSize: 13
                        }

                        Text {
                            text: "›"
                            color: "#FF6A00"
                            font.pixelSize: 14
                            font.weight: Font.Bold
                        }
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    Layout.preferredHeight: 1
                    color: "#223344"
                    visible: !visaoGeralMaximizada
                }

                // Item: Memória
                Item {
                    Layout.fillWidth: true
                    Layout.preferredHeight: 50
                    RowLayout {
                        anchors.fill: parent
                        spacing: 16

                        Rectangle {
                            width: 30; height: 30; radius: 8
                            color: "#0F141B"
                            border.color: "#334455"
                            border.width: 1
                            Text {
                                anchors.centerIn: parent
                                text: "🧠"
                                color: "#F3F7FC"
                                font.pixelSize: 16
                            }
                        }

                        Text {
                            text: "Memória"
                            color: "#F3F7FC"
                            font.pixelSize: 15
                            font.weight: Font.Medium
                            Layout.fillWidth: true
                        }

                        Text {
                            text: "4,0 GB (1,6 GB em uso)"
                            color: "#AAB4C0"
                            font.pixelSize: 13
                        }

                        Text {
                            text: "›"
                            color: "#FF6A00"
                            font.pixelSize: 14
                            font.weight: Font.Bold
                        }
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    Layout.preferredHeight: 1
                    color: "#223344"
                    visible: !visaoGeralMaximizada
                }

                // Item: Serviços
                Item {
                    Layout.fillWidth: true
                    Layout.preferredHeight: 50
                    RowLayout {
                        anchors.fill: parent
                        spacing: 16

                        Rectangle {
                            width: 30; height: 30; radius: 8
                            color: "#0F141B"
                            border.color: "#334455"
                            border.width: 1
                            Text {
                                anchors.centerIn: parent
                                text: "⚙️"
                                color: "#F3F7FC"
                                font.pixelSize: 16
                            }
                        }

                        Text {
                            text: "Serviços"
                            color: "#F3F7FC"
                            font.pixelSize: 15
                            font.weight: Font.Medium
                            Layout.fillWidth: true
                        }

                        Text {
                            text: "5 em execução"
                            color: "#AAB4C0"
                            font.pixelSize: 13
                        }

                        Text {
                            text: "›"
                            color: "#FF6A00"
                            font.pixelSize: 14
                            font.weight: Font.Bold
                        }
                    }
                }

                Item { Layout.fillHeight: true }
            }
        }

        // ---- MOUS (direita, ~22% da largura) ----
        Rectangle {
            id: painelMOUS
            visible: !mousMinimizada
            Layout.preferredWidth: mousMaximizada ? parent.width : 260
            Layout.preferredHeight: mousMaximizada ? parent.height - 170 : 380
            Layout.alignment: Qt.AlignTop
            color: "#1A1F28"
            border.color: mousMaximizada ? "#A99BFF" : "#44A99BFF"
            border.width: mousMaximizada ? 2 : 1
            radius: mousMaximizada ? 0 : 16
            clip: true

            // Barra de título do MOUS
            Rectangle {
                id: barraTituloMOUS
                anchors.top: parent.top
                anchors.left: parent.left
                anchors.right: parent.right
                height: 32
                color: "#2A333F"
                RowLayout {
                    anchors.fill: parent
                    anchors.margins: 8
                    spacing: 8

                    Text {
                        text: "MOUS"
                        color: "#A99BFF"
                        font.pixelSize: 13
                        font.weight: Font.DemiBold
                        Layout.fillWidth: true
                    }

                    // Botão Minimizar
                    Rectangle {
                        id: btnMinMOUS
                        width: 24; height: 24; radius: 12
                        color: "#334455"
                        Text {
                            anchors.centerIn: parent
                            text: "─"
                            color: "#F3F7FC"
                            font.pixelSize: 16
                            font.weight: Font.Bold
                        }
                        MouseArea {
                            anchors.fill: parent
                            onClicked: mousMinimizada = true
                        }
                    }

                    // Botão Maximizar/Restaurar
                    Rectangle {
                        id: btnMaxMOUS
                        width: 24; height: 24; radius: 12
                        color: "#334455"
                        Text {
                            anchors.centerIn: parent
                            text: mousMaximizada ? "❐" : "□"
                            color: "#F3F7FC"
                            font.pixelSize: 14
                            font.weight: Font.Bold
                        }
                        MouseArea {
                            anchors.fill: parent
                            onClicked: mousMaximizada = !mousMaximizada
                        }
                    }

                    // Botão Fechar
                    Rectangle {
                        id: btnCloseMOUS
                        width: 24; height: 24; radius: 12
                        color: "#FF4444"
                        Text {
                            anchors.centerIn: parent
                            text: "×"
                            color: "#FFFFFF"
                            font.pixelSize: 16
                            font.weight: Font.Bold
                        }
                        MouseArea {
                            anchors.fill: parent
                            onClicked: mousMinimizada = true
                        }
                    }
                }
            }

            ColumnLayout {
                anchors.top: barraTituloMOUS.bottom
                anchors.fill: parent
                anchors.margins: 20
                spacing: 16

                // Título MOUS (visível apenas quando não maximizado)
                Text {
                    text: "MOUS"
                    color: "#A99BFF"
                    font.pixelSize: 18
                    font.weight: Font.DemiBold
                    visible: !mousMaximizada
                }

                // Espaço para orb brilhante (violeta com ondas dentro do círculo)
                Item {
                    Layout.preferredWidth: 140
                    Layout.preferredHeight: 140
                    Rectangle {
                        id: orbMOUS
                        anchors.centerIn: parent
                        width: 100; height: 100; radius: 50
                        gradient: Gradient {
                            GradientStop { position: 0.0; color: "#66A99BFF" }
                            GradientStop { position: 0.5; color: "#334488AA" }
                            GradientStop { position: 1.0; color: "#0A0F22" }
                        }
                        border.color: "#A99BFF"
                        border.width: 1

                        // Ondas dentro da esfera (contidas pelo clip do círculo)
                        Rectangle {
                            id: orbWave
                            width: 100; height: 45
                            anchors.centerIn: parent
                            color: "#FF6A00"
                            opacity: 0.25
                            radius: 22
                            clip: true
                        }

                        Text {
                            anchors.centerIn: parent
                            text: root.mousState
                            color: "#F3F7FC"
                            font.pixelSize: 11
                            font.weight: Font.Medium
                        }
                    }
                }

                // Botão Verificar serviços (tema Aurora, laranja DENCK)
                Button {
                    Layout.fillWidth: true
                    Layout.preferredHeight: 40
                    text: "Verificar serviços"
                    font.pixelSize: 13
                    background: Rectangle {
                        color: "#FF6A00"
                        radius: 10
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

                // Campo de mensagem com microfone (esquerda) e avião (direita)
                RowLayout {
                    Layout.fillWidth: true
                    Layout.preferredHeight: 40
                    spacing: 8

                    Rectangle {
                        id: msgField
                        Layout.fillWidth: true
                        color: "#0F141B"
                        border.color: "#334455"
                        border.width: 1
                        radius: 10
                        RowLayout {
                            anchors.fill: parent
                            anchors.margins: 8
                            spacing: 8

                            Text {
                                text: "🎤"
                                color: "#AAB4C0"
                                font.pixelSize: 14
                            }

                            Text {
                                text: "Digite uma mensagem..."
                                color: "#6B7A8C"
                                font.pixelSize: 13
                                Layout.fillWidth: true
                            }

                            Text {
                                text: "✈️"
                                color: "#AAB4C0"
                                font.pixelSize: 14
                            }
                        }
                    }
                }

                // Controles de programa do MOUS
                Rectangle {
                    Layout.fillWidth: true
                    Layout.preferredHeight: 120
                    color: "#0F141B"
                    border.color: "#334455"
                    border.width: 1
                    radius: 8

                    ColumnLayout {
                        anchors.fill: parent
                        anchors.margins: 12
                        spacing: 10

                        Text {
                            text: "Gerenciador de Programas (MOUS)"
                            color: "#A99BFF"
                            font.pixelSize: 12
                            font.weight: Font.DemiBold
                        }

                        RowLayout {
                            spacing: 10

                            // Botão Abrir programa
                            Rectangle {
                                width: 60; height: 32; radius: 6
                                color: "#334455"
                                Text {
                                    anchors.centerIn: parent
                                    text: "Abrir"
                                    color: "#F3F7FC"
                                    font.pixelSize: 11
                                    font.weight: Font.Medium
                                }
                                MouseArea {
                                    anchors.fill: parent
                                    onClicked: {
                                        if (root.bridge) {
                                            root.bridge.sendCommand(JSON.stringify({"FocusDockItem": "launcher"}))
                                            root.activeDockItem = "launcher"
                                        }
                                    }
                                }
                            }

                            // Botão Encerrar programa
                            Rectangle {
                                width: 60; height: 32; radius: 6
                                color: "#334455"
                                Text {
                                    anchors.centerIn: parent
                                    text: "Encerrar"
                                    color: "#F3F7FC"
                                    font.pixelSize: 11
                                    font.weight: Font.Medium
                                }
                                MouseArea {
                                    anchors.fill: parent
                                    onClicked: {
                                        console.log("mous.encerrar_programa")
                                        if (root.bridge) {
                                            root.serviceMessage = "Programa encerrado via MOUS"
                                        }
                                    }
                                }
                            }

                            // Botão Executar dentro
                            Rectangle {
                                width: 60; height: 32; radius: 6
                                color: "#334455"
                                Text {
                                    anchors.centerIn: parent
                                    text: "Executar"
                                    color: "#F3F7FC"
                                    font.pixelSize: 11
                                    font.weight: Font.Medium
                                }
                                MouseArea {
                                    anchors.fill: parent
                                    onClicked: {
                                        console.log("mous.executar_dentro")
                                        if (root.bridge) {
                                            root.serviceMessage = "Executando dentro via MOUS"
                                        }
                                    }
                                }
                            }
                        }

                        RowLayout {
                            spacing: 10

                            // Botão Fechar programa
                            Rectangle {
                                width: 60; height: 32; radius: 6
                                color: "#FF4444"
                                Text {
                                    anchors.centerIn: parent
                                    text: "Fechar"
                                    color: "#FFFFFF"
                                    font.pixelSize: 11
                                    font.weight: Font.Medium
                                }
                                MouseArea {
                                    anchors.fill: parent
                                    onClicked: {
                                        mousMinimizada = true
                                        if (root.bridge) {
                                            root.serviceMessage = "Programa fechado via MOUS"
                                        }
                                    }
                                }
                            }

                            // Botão Minimizar programa
                            Rectangle {
                                width: 60; height: 32; radius: 6
                                color: "#334455"
                                Text {
                                    anchors.centerIn: parent
                                    text: "Minimizar"
                                    color: "#F3F7FC"
                                    font.pixelSize: 11
                                    font.weight: Font.Medium
                                }
                                MouseArea {
                                    anchors.fill: parent
                                    onClicked: {
                                        mousMinimizada = true
                                        if (root.bridge) {
                                            root.serviceMessage = "Programa minimizado via MOUS"
                                        }
                                    }
                                }
                            }

                            // Botão Maximizar programa
                            Rectangle {
                                width: 60; height: 32; radius: 6
                                color: "#334455"
                                Text {
                                    anchors.centerIn: parent
                                    text: "Maximizar"
                                    color: "#F3F7FC"
                                    font.pixelSize: 11
                                    font.weight: Font.Medium
                                }
                                MouseArea {
                                    anchors.fill: parent
                                    onClicked: {
                                        mousMaximizada = !mousMaximizada
                                        if (root.bridge) {
                                            root.serviceMessage = mousMaximizada ? "Programa maximizado via MOUS" : "Programa restaurado via MOUS"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                Item { Layout.fillHeight: true }
            }
        }
    }

    // ========================================================================
    // DOCK INFERIOR CENTRALIZADO (5 ícones em vidro fumê)
    // ========================================================================
    Rectangle {
        id: dock
        anchors.bottom: parent.bottom
        anchors.bottomMargin: 24
        anchors.horizontalCenter: parent.horizontalCenter
        width: 420
        height: 72
        color: "#1A1F28"
        border.color: "#334455"
        border.width: 1
        radius: 36

        RowLayout {
            anchors.fill: parent
            anchors.margins: 10
            spacing: 14

            LauncherIcon {
                id: dockLauncher
                Layout.preferredWidth: 56
                Layout.preferredHeight: 56
                active: root.activeDockItem === "launcher"
                reducedMotion: root.reducedMotion
                symbolKind: "launcher"
                onActivated: {
                    root.activeDockItem = "launcher"
                    if (root.bridge) root.bridge.sendCommand(JSON.stringify({"FocusDockItem": "launcher"}))
                }
            }

            LauncherIcon {
                id: dockFiles
                Layout.preferredWidth: 56
                Layout.preferredHeight: 56
                active: root.activeDockItem === "files"
                reducedMotion: root.reducedMotion
                symbolKind: "files"
                onActivated: {
                    root.activeDockItem = "files"
                    if (root.bridge) root.bridge.sendCommand(JSON.stringify({"FocusDockItem": "files"}))
                }
            }

            LauncherIcon {
                id: dockTerminal
                Layout.preferredWidth: 56
                Layout.preferredHeight: 56
                active: root.activeDockItem === "terminal"
                reducedMotion: root.reducedMotion
                symbolKind: "terminal"
                onActivated: {
                    root.activeDockItem = "terminal"
                    if (root.bridge) root.bridge.sendCommand(JSON.stringify({"FocusDockItem": "terminal"}))
                }
            }

            LauncherIcon {
                id: dockSettings
                Layout.preferredWidth: 56
                Layout.preferredHeight: 56
                active: root.activeDockItem === "settings"
                reducedMotion: root.reducedMotion
                symbolKind: "settings"
                onActivated: {
                    root.activeDockItem = "settings"
                    if (root.bridge) root.bridge.sendCommand(JSON.stringify({"FocusDockItem": "settings"}))
                }
            }

            LauncherIcon {
                id: dockMous
                Layout.preferredWidth: 56
                Layout.preferredHeight: 56
                active: root.activeDockItem === "mous"
                reducedMotion: root.reducedMotion
                symbolKind: "mous"
                onActivated: {
                    root.activeDockItem = "mous"
                    if (root.bridge) root.bridge.sendCommand(JSON.stringify({"FocusDockItem": "mous"}))
                }
            }
        }
    }

    // ========================================================================
    // DETALHES DE DIAGNÓSTICO (rodapé)
    // ========================================================================
    Rectangle {
        id: diagnostico
        anchors.bottom: parent.bottom
        anchors.bottomMargin: 90
        anchors.left: parent.left
        anchors.right: parent.right
        height: 24
        color: "#00000000"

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