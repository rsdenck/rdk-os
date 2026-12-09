import QtQuick 2.15

Item {
    id: root
    width: 64; height: 64
    property bool active: false
    property bool reducedMotion: false
    property string symbolKind: "launcher"   // launcher | files | settings | mous
    signal activated()

    // ========================================================================
    // SÍMBOLO CIRCULAR OFICIAL (arco branco + 4 segmentos + reflexo laranja)
    // O recorte da esfera mantém as ondas dentro do círculo.
    // ========================================================================
    Rectangle {
        id: baseCircle
        anchors.fill: parent
        radius: width / 2
        color: "#111318"
        border.color: root.active ? "#FF6A00" : "#88F3F7FC"
        border.width: 2
        clip: true
    }

    // Arco branco (representação do símbolo oficial)
    Canvas {
        id: arcCanvas
        anchors.fill: parent
        onPaint: {
            var ctx = getContext("2d");
            ctx.clearRect(0, 0, width, height);
            ctx.strokeStyle = "#F3F7FC";
            ctx.lineWidth = 3;
            ctx.beginPath();
            ctx.arc(width / 2, height / 2, width / 2 - 8, -2.2, 1.0);
            ctx.stroke();
            // quatro segmentos
            var seg = ["#F3F7FC", "#DDE5EE", "#C9D3DD", "#B8C4D0"];
            for (var i = 0; i < 4; i++) {
                ctx.strokeStyle = seg[i];
                ctx.beginPath();
                ctx.arc(width / 2, height / 2, width / 2 - 18, -0.8 + i * 0.55, -0.4 + i * 0.55);
                ctx.stroke();
            }
        }
        Component.onCompleted: requestPaint()
    }

    // Ícones próprios por tipo (substituem as letras F/S/A)
    Canvas {
        id: iconCanvas
        anchors.fill: parent
        visible: root.symbolKind !== "launcher"
        onPaint: {
            var ctx = getContext("2d");
            ctx.clearRect(0, 0, width, height);
            ctx.strokeStyle = "#F3F7FC";
            ctx.lineWidth = 3;
            ctx.lineCap = "round";
            ctx.lineJoin = "round";

            var cx = width / 2;
            var cy = height / 2;
            var r = width / 2 - 14;

            if (root.symbolKind === "files") {
                // Ícone de arquivo/pasta: retângulo com aba
                ctx.beginPath();
                ctx.moveTo(cx - r * 0.6, cy - r * 0.5);
                ctx.lineTo(cx - r * 0.6, cy + r * 0.5);
                ctx.lineTo(cx + r * 0.6, cy + r * 0.5);
                ctx.lineTo(cx + r * 0.6, cy - r * 0.2);
                ctx.lineTo(cx + r * 0.2, cy - r * 0.2);
                ctx.lineTo(cx + r * 0.2, cy - r * 0.5);
                ctx.lineTo(cx - r * 0.6, cy - r * 0.5);
                ctx.stroke();
            } else if (root.symbolKind === "settings") {
                // Ícone de engrenagem: círculo com dentes
                ctx.beginPath();
                for (var i = 0; i < 8; i++) {
                    var a1 = i * Math.PI / 4;
                    var a2 = a1 + Math.PI / 16;
                    ctx.moveTo(cx + Math.cos(a1) * r * 0.85, cy + Math.sin(a1) * r * 0.85);
                    ctx.lineTo(cx + Math.cos(a2) * r * 0.85, cy + Math.sin(a2) * r * 0.85);
                    ctx.lineTo(cx + Math.cos(a2) * r, cy + Math.sin(a2) * r);
                    ctx.lineTo(cx + Math.cos(a1 + Math.PI / 16) * r, cy + Math.sin(a1 + Math.PI / 16) * r);
                }
                ctx.stroke();
                ctx.beginPath();
                ctx.arc(cx, cy, r * 0.35, 0, 2 * Math.PI);
                ctx.stroke();
            } else if (root.symbolKind === "mous") {
                // Ícone MOUS: círculo interno com ponto central
                ctx.beginPath();
                ctx.arc(cx, cy, r * 0.7, 0, 2 * Math.PI);
                ctx.stroke();
                ctx.beginPath();
                ctx.arc(cx, cy, r * 0.25, 0, 2 * Math.PI);
                ctx.stroke();
            }
        }
        Component.onCompleted: requestPaint()
    }

    // Texto do rótulo abaixo do ícone (apenas no dock inferior)
    Text {
        id: rotulo
        anchors.top: baseCircle.bottom
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.topMargin: 4
        color: root.active ? "#FF6A00" : "#AAB4C0"
        font.pixelSize: 10
        text: root.symbolKind === "launcher" ? "Launcher"
             : root.symbolKind === "files" ? "Arquivos"
             : root.symbolKind === "settings" ? "Ajustes"
             : root.symbolKind === "mous" ? "MOUS"
             : ""
        visible: width >= 60
    }

    // Reflexo laranja DENCK #FF6A00 percorre borda interna uma vez ao receber foco.
    Rectangle {
        id: reflex
        width: 10; height: 10; radius: 5
        color: "#FF6A00"
        visible: false
        x: root.width / 2 - 5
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
                startX: root.width / 2; startY: 6
                PathArc { x: root.width - 6; y: root.height / 2; radiusX: root.width / 2 - 6; radiusY: root.height / 2 - 6 }
                PathArc { x: root.width / 2; y: root.height - 6; radiusX: root.width / 2 - 6; radiusY: root.height / 2 - 6 }
                PathArc { x: 6; y: root.height / 2; radiusX: root.width / 2 - 6; radiusY: root.height / 2 - 6 }
                PathArc { x: root.width / 2; y: 6; radiusX: root.width / 2 - 6; radiusY: root.height / 2 - 6 }
            }
        }
        PropertyAction { target: reflex; property: "visible"; value: false }
        onFinished: {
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