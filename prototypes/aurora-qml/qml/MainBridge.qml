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

    // ===== ANIMAÇÃO SINUSOIDAL RDK AURORA =====
    // Timer-based waves in the lower half of the screen
    // Cores: grafite, ondas em tons mais claros
    // Movement: slow sinusoidal, ~24 second cycle
    // Pauses when reducedMotion=true

    property real animaTempo: (new Date()).time / 1000
    property real fase1: 0
    property real fase2: 2 * Math.PI / 3
    property real fase3: 4 * Math.PI / 3

    property real amp1: 20
    property real amp2: 30
    property real amp3: 15

    property real freq1: 0.5
    property real freq2: 0.7
    property real freq3: 0.3

    property bool reducedMotion: false

    // === TIMER DE ANIMAÇÃO ===
    Timer {
        id: ondaTimer
        interval: 16
        repeat: true
        running: reducedMotion ? false : true
        
        onTriggered: {
            var t = (new Date()).time / 1000
            
            // Layer 1 - onda principal (más próxima do dock)
            onda1.y = parent.height - 70 + Math.sin(t * freq1 * Math.PI * 2 + fase1) * amp1 * 0.75
            
            // Layer 2 - onda secundária com fase diferente
            onda2.y = parent.height - 60 + Math.sin(t * freq2 * Math.PI * 2 + fase2) * amp2 * 0.5
            
            // Layer 3 - onda terciária com fase deslocada
            onda3.y = parent.height - 50 + Math.sin(t * freq3 * Math.PI * 2 + fase3) * amp3 * 0.25
        }
    }

    // === CAMADAS DE ONDAS ===
    // Três retângulos de vidro fumê na metade inferior
    // Positioned using x, y, width, height properties (avoiding anchor binding issues)

    Rectangle {
        id: onda1
        x: 50
        y: parent.height - 70
        width: parent.width - 100
        height: 50
        color: "#171B20"
    }

    Rectangle {
        id: onda2
        x: 80
        y: parent.height - 60
        width: parent.width - 140
        height: 40
        color: "#14181E"
    }

    Rectangle {
        id: onda3
        x: 100
        y: parent.height - 50
        width: parent.width - 180
        height: 30
        color: "#111520"
    }

    // === GRADIENTE DE FUNDO ===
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