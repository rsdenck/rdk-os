import QtQuick 2.15
import QtQuick.Controls 2.15
import QtQuick.Layouts 1.15

ApplicationWindow {
    id: root
    width: 1280
    height: 720
    visible: true
    color: "#0B0B0D"
    title: "RDK Aurora Prototype"

    // Estado vindo do Rust (ponte). No protótipo host, valores demo.
    property string activeDockItem: "launcher"
    property string autonomousState: "Repouso"
    property string serviceStatus: "Unknown"
    property string serviceMessage: "Nenhuma verificação realizada."
    property bool reducedMotion: false

    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            GradientStop { position: 0.0; color: "#0B0B0D" }
            GradientStop { position: 1.0; color: "#16213E" }
        }
    }

    RowLayout {
        anchors.fill: parent
        anchors.margins: 24
        spacing: 24

        Dock {
            id: dock
            Layout.preferredWidth: 96
            Layout.fillHeight: true
            activeItem: root.activeDockItem
            onItemActivated: (name) => {
                root.activeDockItem = name
                // ponte Rust: auroraCore.apply(FocusDockItem(name))
                console.log("dock.activate", name)
            }
        }

        ColumnLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 16

            Text {
                text: "RDK Aurora"
                color: "#F3F7FC"
                font.pixelSize: 28
                font.weight: Font.Light
            }
            Text {
                text: "Protótipo QML + Rust (estado da sessão no núcleo Rust)"
                color: "#AAB4C0"
                font.pixelSize: 14
            }

            AutonomousPanel {
                Layout.fillWidth: true
                Layout.fillHeight: true
                stateName: root.autonomousState
                serviceStatus: root.serviceStatus
                serviceMessage: root.serviceMessage
                reducedMotion: root.reducedMotion
                onCheckServices: {
                    root.serviceStatus = "Checking"
                    root.serviceMessage = "Verificando serviços..."
                    // ponte Rust: auroraCore.apply(CheckServices) -> service.status
                    console.log("service.check")
                }
            }
        }
    }
}
