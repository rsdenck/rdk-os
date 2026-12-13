import "."
import QtQuick 2.15

Canvas {
    id: waves
    property bool animate: true
    property real intensity: 0.55
    property real speed: 1.0
    property real phase: 0
    onPhaseChanged: requestPaint()
    onIntensityChanged: requestPaint()
    onWidthChanged: requestPaint()
    onHeightChanged: requestPaint()
    onVisibleChanged: { if (visible) requestPaint() }
    Timer {
        interval: 50
        repeat: true
        running: waves.animate && waves.visible && waves.width > 0
        onTriggered: waves.phase = (waves.phase + 0.045 * waves.speed) % (Math.PI * 2)
    }
    Connections { target: Theme; function onOrangeChanged() { waves.requestPaint() } }
    onPaint: {
        const ctx = getContext("2d")
        ctx.clearRect(0, 0, width, height)
        if (width <= 0 || height <= 0) return
        const glow = ctx.createRadialGradient(width * 0.5, height * 0.52, 0,
                                              width * 0.5, height * 0.52, Math.max(width, height) * 0.7)
        const gA = 0.10 * waves.intensity
        glow.addColorStop(0, Theme.tint("rgba(138,77,255,") + (gA + 0.05) + ")")
        glow.addColorStop(0.45, Theme.tint("rgba(90,120,255,") + gA + ")")
        glow.addColorStop(1, Theme.tint("rgba(20,10,50,0)"))
        ctx.fillStyle = glow
        ctx.fillRect(0, 0, width, height)

        const layers = 6
        const step = 18
        for (let i = 0; i < layers; i++) {
            const baseY = height * (0.12 + i * 0.155)
            const amp = height * (0.022 + 0.016 * Math.sin(i * 1.3 + waves.phase * 0.7))
            const drift = waves.phase * (0.8 + i * 0.15)
            ctx.beginPath()
            for (let x = 0; x <= width; x += step) {
                const y = baseY
                    + Math.sin(x / 210 * (1 + i * 0.12) + drift) * amp
                    + Math.sin(x / 85 + waves.phase * 1.6 + i * 2.1) * amp * 0.45
                    + Math.sin(x / 33 + waves.phase * 2.4 + i) * amp * 0.18
                if (x === 0) ctx.moveTo(x, y)
                else ctx.lineTo(x, y)
            }
            const alpha = (0.06 + 0.05 * Math.sin(i * 1.7 + waves.phase)) * (0.5 + waves.intensity)
            const g = ctx.createLinearGradient(0, 0, width, 0)
            g.addColorStop(0, Theme.tint("rgba(120,80,255,0)"))
            g.addColorStop(0.5, Theme.tint("rgba(170,130,255,") + Math.max(0.02, alpha) + ")")
            g.addColorStop(1, Theme.tint("rgba(80,60,230,0)"))
            ctx.strokeStyle = g
            ctx.lineWidth = 1.4
            ctx.stroke()
        }
    }
}
