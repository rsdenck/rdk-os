import QtQuick 2.15
import QtQuick.Controls 2.15
import QtQuick.Layouts 1.15

ApplicationWindow {
    id: root
    width: 1280
    height: 720
    visible: true
    color: "#0B0B0D"
    title: "RDK Aurora Prototype (Bridge)"

    // auroraBridge é exposto pelo C++ (context property). Fallback para demo local.
    property var bridge: (typeof auroraBridge !== "undefined") ? auroraBridge : null

    // ===== FUNDO RDK AURORA =====
    // Camada base grafite - a funda mais baixa, trás de todo o UI
    // Cores do tema: grafite #0B0B0D, laranja DENCK #FF6A00, violeta #A99BFF
    Rectangle {
        id: auroraBase
        anchors.fill: parent
        color: "#0B0B0D"
    }

    // Gradiente suave em cima da base grafite
    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            GradientStop { position: 0.0; color: "#0B0B0D" }
            GradientStop { position: 1.0; color: "#16213E" }
        }
    }

    // === LINHA PRATEADA NO TOPO ===
    Rectangle {
        anchors.topMargin: 4
        anchors.leftMargin: 4
        anchors.rightMargin: 4
        anchors.top: parent.top
        width: parent.width
        height: 1
        color: "#77FFFFFF"
    }

    // === DOCK ÁREA ===
    RowLayout {
        anchors.fill: parent
        anchors.margins: 24
        spacing: 24
        Dock {
            Layout.preferredWidth: 96; Layout.fillHeight: true
            activeItem: bridge ? bridge.activeDockItem : "launcher"
            onItemActivated: (name) => { if (bridge) bridge.sendCommand(JSON.stringify({"FocusDockItem": name})) }
        }
        ColumnLayout {
            Layout.fillWidth: true; Layout.fillHeight: true; spacing: 16
            Text { text: "RDK Aurora"; color: "#F3F7FC"; font.pixelSize: 28; font.weight: Font.Light }
            Text { text: bridge ? "Estado vindo do Rust via ponte (auroraBridge)" : "ERRO: auroraBridge ausente (modo não permitido)"; color: bridge ? "#AAB4C0" : "#FF6A6A"; font.pixelSize: 14 }
            AutonomousPanel {
                Layout.fillWidth: true; Layout.fillHeight: true
                stateName: bridge ? bridge.autonomousState : "SemPonte"
                serviceStatus: bridge ? bridge.serviceStatus : "Unavailable"
                serviceMessage: bridge ? bridge.serviceMessage : "ERRO: ponte auroraBridge ausente; UI não deve cair em demo silencioso."
                onCheckServices: { if (bridge) bridge.checkServices(); else console.log("ERROR:no_bridge") }
            }
        }
    }
}