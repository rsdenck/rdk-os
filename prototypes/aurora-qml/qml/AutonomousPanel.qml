import QtQuick 2.15
import QtQuick.Controls 2.15
import QtQuick.Layouts 1.15

Rectangle {
    id: panel
    radius: 20
    color: "#44101218"
    border.color: "#33A99BFF"
    border.width: 1

    property string stateName: "Repouso"
    property string serviceStatus: "Unknown"
    property string serviceMessage: ""
    property bool reducedMotion: false
    signal checkServices()

    RowLayout {
        anchors.fill: parent
        anchors.margins: 24
        spacing: 24

        // Esfera de água (AUTONOMOUS) - violeta reservado ao AUTONOMOUS.
        Item {
            Layout.preferredWidth: 220
            Layout.preferredHeight: 220
            Rectangle {
                id: orb
                anchors.centerIn: parent
                width: 180; height: 180; radius: 90
                gradient: Gradient {
                    GradientStop { position: 0.0; color: "#66A99BFF" }
                    GradientStop { position: 1.0; color: "#22334488" }
                }
                border.color: "#A99BFF"
                border.width: 1

                Rectangle { // "água" interna
                    anchors.centerIn: parent
                    width: 150; height: 150; radius: 75
                    color: "#332A2355"
                    clip: true
                    Rectangle {
                        id: wave
                        width: 220; height: 120; radius: 60
                        color: "#55A99BFF"
                        x: -20
                        y: panel.stateName === "Ouvindo" ? 40 : (panel.stateName === "Processando" ? 55 : 70)
                        Behavior on y { NumberAnimation { duration: panel.reducedMotion ? 0 : 600; easing.type: Easing.InOutSine } }
                        SequentialAnimation on x {
                            running: !panel.reducedMotion && panel.visible
                            loops: Animation.Infinite
                            NumberAnimation { from: -30; to: -10; duration: 1600; easing.type: Easing.InOutSine }
                            NumberAnimation { from: -10; to: -30; duration: 1600; easing.type: Easing.InOutSine }
                        }
                    }
                }

                Text {
                    anchors.centerIn: parent
                    text: panel.stateName
                    color: "#F3F7FC"
                    font.pixelSize: 14
                    font.weight: Font.Medium
                }
            }
        }

        ColumnLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 12
            Text { text: "AUTONOMOUS"; color: "#A99BFF"; font.pixelSize: 20; font.weight: Font.DemiBold }
            Text { text: "Estado: " + panel.stateName; color: "#F3F7FC"; font.pixelSize: 15 }
            Text {
                text: "Serviços: " + panel.serviceStatus
                color: panel.serviceStatus === "Ok" ? "#8EE6A0" : (panel.serviceStatus === "Checking" ? "#FFCC66" : "#F3F7FC")
                font.pixelSize: 14
            }
            Text { text: panel.serviceMessage; color: "#C9D3DD"; wrapMode: Text.Wrap; Layout.fillWidth: true }

            Button {
                text: "Verificar serviços"
                onClicked: panel.checkServices()
                // ação tipada -> Rust -> service.status (ou demo)
            }

            Text {
                text: "Nota: no host usa fonte DEMO. No guest QEMU, conectar ao contrato service.status via IPC."
                color: "#99A6B3"
                font.pixelSize: 11
                wrapMode: Text.Wrap
                Layout.fillWidth: true
            }
            Item { Layout.fillHeight: true }
        }
    }
}
