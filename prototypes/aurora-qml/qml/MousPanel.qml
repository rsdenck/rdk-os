import QtQuick 2.15
import QtQuick.Controls 2.15
import QtQuick.Layouts 1.15

Rectangle {
    id: panel
    radius: 20
    color: "#1A1A1A"
    border.color: "#77FFFFFF"
    border.width: 1

    property string stateName: "Pronto"
    property string serviceStatus: "Unknown"
    property string serviceMessage: ""
    property bool reducedMotion: false
    signal checkServices()

    // Layout: esfera de MOUS à esquerda, painel de info à direita
    RowLayout {
        anchors.fill: parent
        anchors.margins: 24
        spacing: 24

        // --- Esfera de MOUS (círculo com ondas dentro) ---
        Item {
            Layout.preferredWidth: 200
            Layout.preferredHeight: 200

            // Contorno do círculo
            Rectangle {
                anchors.centerIn: parent
                width: 160; height: 160; radius: 80
                color: "transparent"
                border.color: "#A99BFF"
                border.width: 2
            }

            // Esfera/órbita violeta
            Rectangle {
                anchors.centerIn: parent
                width: 140; height: 140; radius: 70
                color: "#44A99BFF"
                // O recorte é feito pelo Rectangle abaixo com clip: true
            }

            // Camada de "água" interna - recortada ao círculo
            Rectangle {
                anchors.centerIn: parent
                width: 120; height: 120; radius: 60
                color: "#332A2355"
                clip: true // IMPORTANTE: ondas permanecem dentro do círculo

                // Ondas dentro do círculo
                Rectangle {
                    id: wave
                    anchors.centerIn: parent
                    width: 120; height: 80; radius: 40
                    color: "#55A99BFF"
                    // Posição baseada no estado
                    y: stateName === "Ouvindo" ? 30 : (stateName === "Processando" ? 45 : 20)
                    // Animação suave quando não reduzir movimento
                    Behavior on y { NumberAnimation { duration: reducedMotion ? 0 : 600; easing.type: Easing.InOutSine } }
                }
            }

            // Texto do estado
            Text {
                anchors.centerIn: parent
                text: stateName
                color: "#F3F7FC"
                font.pixelSize: 14
                font.weight: Font.Medium
            }
        }

        // --- Painel de informações à direita ---
        ColumnLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 12

            // Título do MOUS
            Text {
                text: "MOUS"
                color: "#A99BFF"
                font.pixelSize: 20
                font.weight: Font.DemiBold
            }

            // Status
            Text {
                text: "Estado: " + panel.stateName
                color: "#F3F7FC"
                font.pixelSize: 15
            }

            // Status do serviço
            Text {
                text: "Serviços: " + panel.serviceStatus
                color: panel.serviceStatus === "Ok" ? "#8EE6A0" : (panel.serviceStatus === "Checking" ? "#FFCC66" : "#F3F7FC")
                font.pixelSize: 14
            }

            // Mensagem do serviço
            Text {
                text: panel.serviceMessage
                color: "#C9D3DD"
                font.pixelSize: 14
                wrapMode: Text.Wrap
                Layout.fillWidth: true
            }

            // Botão Verificar serviços
            Button {
                text: "Verificar serviços"
                onClicked: panel.checkServices()
                // ação tipada -> Rust -> service.status (ou demo)
            }

            // Detalhes de diagnóstico (movidos da exibição principal)
            Text {
                text: "Diagnóstico: ponte Qt/Rust ativa, serviço aguardando entrada do usuário"
                color: "#99A6B3"
                font.pixelSize: 11
                wrapMode: Text.Wrap
                Layout.fillWidth: true
                visible: false // oculto por padrão; pode ser ativado via bridge
            }

            Item { Layout.fillHeight: true }
        }
    }
}
