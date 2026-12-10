import QtQuick 2.15

Item {
    id: glyph
    property string kind: ""
    Image {
        anchors.centerIn: parent
        width: 30; height: 30
        visible: glyph.kind === "launcher"
        source: "../assets/rdk-symbol.png"
        fillMode: Image.PreserveAspectFit
    }
    Canvas {
        anchors.centerIn: parent
        width: 31; height: 31
        visible: glyph.kind !== "launcher"
        onPaint: {
            const c = getContext("2d")
            c.clearRect(0,0,width,height)
            c.strokeStyle = "#f3f7fc"
            c.lineWidth = 1.45
            c.lineJoin = "round"
            c.lineCap = "round"
            c.beginPath()
            if (glyph.kind === "files") {
                c.moveTo(3,24); c.lineTo(3,7); c.lineTo(11,7); c.lineTo(14,10)
                c.lineTo(28,10); c.lineTo(28,24); c.closePath()
                c.moveTo(3,13); c.lineTo(28,13)
            } else if (glyph.kind === "terminal") {
                c.rect(3,6,25,19)
                c.moveTo(8,11); c.lineTo(12,15); c.lineTo(8,19)
                c.moveTo(16,19); c.lineTo(22,19)
            } else if (glyph.kind === "settings") {
                for (let i=0;i<=32;i++) {
                    const a=i*Math.PI/16, r=i%4===1 || i%4===2 ? 13 : 10
                    const x=15.5+Math.cos(a)*r, y=15.5+Math.sin(a)*r
                    if (i===0) c.moveTo(x,y); else c.lineTo(x,y)
                }
                c.closePath(); c.moveTo(20,15.5); c.arc(15.5,15.5,4.5,0,2*Math.PI)
            } else {
                c.arc(15.5,15.5,13,0,Math.PI*2)
                c.stroke(); c.clip(); c.beginPath()
                for (let n=0;n<4;n++) for (let k=0;k<=30;k++) {
                    const y=8+n*5+Math.sin(k/3.8)*1.9
                    if (k===0) c.moveTo(k,y); else c.lineTo(k,y)
                }
            }
            c.stroke()
        }
    }
}
