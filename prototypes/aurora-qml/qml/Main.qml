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

    // Estado vindo do Rust (ponte). No protótipo host, valores demo.
    property string activeDockItem: "launcher"
    property string autonomousState: "Repouso"
    property string serviceStatus: "Unknown"
    property string serviceMessage: "Nenhuma verificação realizada."
    property bool reducedMotion: false

    // ===== ESTRUTURA DE ÁREA DE TRABALHO 1280×720 =====
    // Referência visual: img/Desktop Aurora - MOUS.png

    // --- Barra superior fina (altura ~21% = ~151px) ---
    Rectangle {
        id: topBar
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        height: 24
        color: "#1A1A1A"
        border.color: "#77FFFFFF"
        border.width: 1
    }

    // --- Área de trabalho visível ---
    Rectangle {
        id: workArea
        anchors.top: topBar.bottom
        anchors.topMargin: 4
        anchors.left: parent.left
        anchors.leftMargin: 4
        anchors.right: parent.right
        anchors.rightMargin: 4
        anchors.bottom: dock.bottom
        anchors.bottomMargin: 24
        color: "#0B0B0D"
    }

    // --- Visão Geral (esquerda, ~49% da largura = ~627px) ---
    Rectangle {
        id: overviewWindow
        width: Math.floor(parent.width * 0.49)
        height: workArea.height
        x: 4
        y: workArea.y
        radius: 8
        color: "#16213E"
        border.color: "#77FFFFFF"
        border.width: 1
        Text {
            anchors.centerIn: parent
            text: "Visão Geral"
            color: "#F3F7FC"
            font.pixelSize: 24
        }
    }

    // --- Painel MOUS (direita, ~22% da largura = ~282px) ---
    Rectangle {
        id: mousPanel
        width: Math.floor(parent.width * 0.22)
        height: workArea.height
        x: parent.width - width - 4
        y: workArea.y
        radius: 8
        color: "#16213E"
        border.color: "#77FFFFFF"
        border.width: 1
        Text {
            anchors.centerIn: parent
            text: "MOUS"
            color: "#A99BFF"
            font.pixelSize: 24
        }
    }

    // --- Dock inferior centralizada (usando Dock original) ---
    Dock {
        id: dock
        anchors.bottom: parent.bottom
        anchors.bottomMargin: 24
        anchors.horizontalCenter: parent.horizontalCenter
        Layout.preferredWidth: 960
        Layout.fillHeight: true
        activeItem: root.activeDockItem
        onItemActivated: (name) => {
            root.activeDockItem = name
            console.log("dock.activate", name)
        }
    }

    // ===== TEMA COMUM =====
    // Cores do tema Aurora
    // Grafite: #0B0B0D (fundo principal)
    // Superfícies: #16213E (cartões, áreas), #1A1A1A (barra superior)
    // Texto principal: #F3F7FC
    // Texto secundário: #AAB4C0
    // Acento laranja DENCK: #FF6A00 (ícones ativos)
    // Violeta MOUS: #A99BFF (elementos MOUS)
    // Borda prata fina: #77FFFFFF
    // Efeito vidro/fumê: cores com opacidade 22% (hex 22 prefixo)

    // Reduced motion: quando root.reducedMotion=true, animações pausam
    // O timer sinusoidal do MainBridge.obm respeita this config
}
