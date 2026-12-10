import QtQuick 2.15

Item {
    id: root
    width: 64
    height: 64
    property bool active: false
    property bool reducedMotion: false
    property string symbolKind: "launcher"
    signal activated()

    activeFocusOnTab: true
    Accessible.role: Accessible.Button
    Accessible.name: {
        switch (symbolKind) {
        case "files": return "Arquivos"
        case "settings": return "Configurações"
        case "mous": return "Abrir MOUS"
        default: return "Abrir Visão geral"
        }
    }
    Accessible.onPressAction: root.activated()

    Rectangle {
        anchors.fill: parent
        radius: width / 2
        color: "#111318"
        border.color: root.activeFocus ? "#FF6A00" : root.active ? "#AAB8CA" : "#586474"
        border.width: root.activeFocus ? 2 : 1
    }

    Image {
        anchors.centerIn: parent
        width: parent.width - 10
        height: width
        visible: root.symbolKind === "launcher"
        source: "../assets/rdk-symbol.png"
        fillMode: Image.PreserveAspectFit
        mipmap: true
    }

    DockGlyph {
        anchors.fill: parent
        visible: root.symbolKind !== "launcher"
        kind: root.symbolKind
    }

    Rectangle {
        id: reflex
        width: 5
        height: 5
        radius: width / 2
        color: "#FF6A00"
        visible: reflexAnim.running
    }

    PathAnimation {
        id: reflexAnim
        target: reflex
        duration: 700
        anchorPoint: Qt.point(reflex.width / 2, reflex.height / 2)
        path: Path {
            startX: root.width * 0.65
            startY: root.height * 0.50
            PathArc {
                x: root.width * 0.50
                y: root.height * 0.35
                radiusX: root.width * 0.15
                radiusY: root.height * 0.15
                direction: PathArc.Counterclockwise
            }
            PathArc {
                x: root.width * 0.35
                y: root.height * 0.50
                radiusX: root.width * 0.15
                radiusY: root.height * 0.15
                direction: PathArc.Counterclockwise
            }
            PathArc {
                x: root.width * 0.50
                y: root.height * 0.65
                radiusX: root.width * 0.15
                radiusY: root.height * 0.15
                direction: PathArc.Counterclockwise
            }
        }
    }

    function updateReflex() {
        if (activeFocus && visible && !reducedMotion && symbolKind === "launcher")
            reflexAnim.start()
        else
            reflexAnim.stop()
    }

    onActiveFocusChanged: updateReflex()
    onVisibleChanged: { if (!visible) reflexAnim.stop() }
    onReducedMotionChanged: { if (reducedMotion) reflexAnim.stop() }

    MouseArea {
        anchors.fill: parent
        hoverEnabled: true
        onEntered: root.forceActiveFocus(Qt.MouseFocusReason)
        onClicked: root.activated()
    }
    Keys.onReturnPressed: root.activated()
    Keys.onSpacePressed: root.activated()
}
