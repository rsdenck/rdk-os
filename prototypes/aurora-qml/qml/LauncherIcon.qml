import QtQuick 2.15

Item {
    id: root
    width: 64; height: 64
    property bool active: false
    property bool reducedMotion: false
    signal activated()

    // Símbolo circular oficial simplificado (arco branco + 4 segmentos).
    // A arte final deve usar img/rdk_logo_unica.webp como base.
    Rectangle {
        anchors.fill: parent
        radius: width/2
        color: "#111318"
        border.color: root.active ? "#FF6A00" : "#88F3F7FC"
        border.width: 2
    }

    // Arco branco (representação)
    Canvas {
        id: arc
        anchors.fill: parent
        onPaint: {
            var ctx = getContext("2d");
            ctx.clearRect(0,0,width,height);
            ctx.strokeStyle = "#F3F7FC";
            ctx.lineWidth = 3;
            ctx.beginPath();
            ctx.arc(width/2, height/2, width/2 - 8, -2.2, 1.0);
            ctx.stroke();
            // quatro segmentos
            var seg = ["#F3F7FC","#DDE5EE","#C9D3DD","#B8C4D0"];
            for (var i=0;i<4;i++) {
                ctx.strokeStyle = seg[i];
                ctx.beginPath();
                ctx.arc(width/2, height/2, width/2 - 18, -0.8 + i*0.55, -0.4 + i*0.55);
                ctx.stroke();
            }
        }
        Component.onCompleted: requestPaint()
    }

    // Reflexo laranja DENCK #FF6A00 percorre borda interna uma vez ao receber foco.
    Rectangle {
        id: reflex
        width: 10; height: 10; radius: 5
        color: "#FF6A00"
        visible: false
        x: root.width/2 - 5
        y: 4
    }

    SequentialAnimation {
        id: reflexAnim
        running: false
        PropertyAction { target: reflex; property: "visible"; value: true }
        PathAnimation {
            target: reflex
            duration: root.reducedMotion ? 0 : 700
            path: Path {
                startX: root.width/2; startY: 6
                PathArc { x: root.width-6; y: root.height/2; radiusX: root.width/2-6; radiusY: root.height/2-6 }
                PathArc { x: root.width/2; y: root.height-6; radiusX: root.width/2-6; radiusY: root.height/2-6 }
                PathArc { x: 6; y: root.height/2; radiusX: root.width/2-6; radiusY: root.height/2-6 }
                PathArc { x: root.width/2; y: 6; radiusX: root.width/2-6; radiusY: root.height/2-6 }
            }
        }
        PropertyAction { target: reflex; property: "visible"; value: false }
        onFinished: {
            // notifica Rust: finish_launcher_reflex()
            console.log("launcher.reflex.done")
        }
    }

    onActiveChanged: {
        if (active && !reducedMotion) {
            reflexAnim.restart()
        } else {
            reflexAnim.stop()
            reflex.visible = false
        }
    }

    MouseArea {
        anchors.fill: parent
        hoverEnabled: true
        onEntered: root.activated()
        onClicked: root.activated()
    }
    Keys.onReturnPressed: root.activated()
    activeFocusOnTab: true
}
