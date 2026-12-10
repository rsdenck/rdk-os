import QtQuick 2.15

Canvas {
    id: orb
    property bool animate: true
    property bool busy: false
    property real phase: 0
    onPhaseChanged: requestPaint()
    onBusyChanged: requestPaint()
    onWidthChanged: requestPaint()
    onHeightChanged: requestPaint()
    Timer {
        interval: 48
        repeat: true
        running: orb.animate && orb.visible
        onTriggered: orb.phase = (orb.phase + (orb.busy ? 0.09 : 0.035)) % (Math.PI * 2)
    }
    onPaint: {
        const ctx = getContext("2d"), x = width / 2, y = height / 2
        const r = Math.min(x, y) * 0.75
        if (r <= 0) return
        ctx.clearRect(0, 0, width, height)
        const glow = ctx.createRadialGradient(x, y, r * 0.75, x, y, r * 1.3)
        glow.addColorStop(0, "rgba(147,119,255,0.5)")
        glow.addColorStop(1, "rgba(147,119,255,0)")
        ctx.fillStyle = glow
        ctx.fillRect(0, 0, width, height)
        ctx.save()
        ctx.beginPath()
        ctx.arc(x, y, r, 0, 2 * Math.PI)
        ctx.clip()
        const water = ctx.createRadialGradient(x - r * 0.3, y - r * 0.65, 0, x, y, r * 1.28)
        water.addColorStop(0, "#c7bbff")
        water.addColorStop(0.39, "#7867cf")
        water.addColorStop(0.69, "#382873")
        water.addColorStop(1, "#b7a1ff")
        ctx.fillStyle = water
        ctx.fillRect(0, 0, width, height)
        for (let i = 0; i < 5; i++) {
            ctx.beginPath()
            for (let j = 0; j <= 64; j++) {
                const u = j / 64
                const px = x - r + 2 * r * u
                const py = y + r * (-0.48 + i * 0.23)
                         + r * 0.11 * Math.sin(u * 9 + i * 0.57 - phase)
                if (j === 0) ctx.moveTo(px, py)
                else ctx.lineTo(px, py)
            }
            ctx.strokeStyle = "rgba(182,147,255,0.28)"
            ctx.lineWidth = 5
            ctx.stroke()
            ctx.strokeStyle = "rgba(235,218,255,0.75)"
            ctx.lineWidth = 1.2
            ctx.stroke()
        }
        ctx.restore()
        ctx.beginPath()
        ctx.arc(x, y, r, 0, Math.PI * 2)
        ctx.strokeStyle = "rgba(221,207,255,0.8)"
        ctx.lineWidth = 1
        ctx.stroke()
    }
}
