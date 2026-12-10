import QtQuick 2.15

Canvas {
    id: orb
    property bool animate: true
    property string voiceState: "Repouso"
    property real inputLevel: 0
    property real outputLevel: 0
    property string accessibleStatus: ""
    property bool simple: false
    property real inclination: 0
    property real speechMotion: animate && voiceState === "Falando" ? (0.25 + 0.75 * outputLevel) : 0
    transform: Translate { y: Math.sin(orb.phase) * 4 * orb.speechMotion }
    Behavior on speechMotion {
        enabled: orb.animate
        NumberAnimation { duration: 220; easing.type: Easing.OutSine }
    }
    readonly property real level: voiceState === "Ouvindo" ? inputLevel
        : voiceState === "Falando" ? outputLevel : 0
    readonly property color contour: voiceState === "AguardandoAprovacao" ? "#FFD28C"
        : voiceState === "Falha" ? "#F2A1D4" : "#DDC8FF"
    Accessible.name: "MOUS"
    Accessible.description: accessibleStatus || voiceState
    property real phase: 0
    onPhaseChanged: requestPaint()
    onVoiceStateChanged: requestPaint()
    onLevelChanged: requestPaint()
    onSpeechMotionChanged: requestPaint()
    onInclinationChanged: requestPaint()
    onSimpleChanged: requestPaint()
    onVisibleChanged: { if (visible) requestPaint() }
    onWidthChanged: requestPaint()
    onHeightChanged: requestPaint()
    Timer {
        interval: orb.simple ? 70 : 45
        repeat: true
        running: orb.animate && orb.visible && orb.voiceState !== "Repouso"
        onTriggered: orb.phase = (orb.phase + (orb.voiceState === "Executando" ? 0.13 : 0.05) + orb.level * 0.09) % (Math.PI * 2)
    }
    onPaint: {
        const ctx = getContext("2d"), x = width / 2, y = height / 2
        const pulse = orb.animate && (orb.voiceState === "Executando" || orb.voiceState === "Falha")
            ? 1 + Math.sin(orb.phase * 3) * 0.018 : 1
        const r = Math.min(x, y) * 0.81 * pulse
        if (r <= 0) return
        ctx.clearRect(0, 0, width, height)
        const glow = ctx.createRadialGradient(x, y, r * 0.75, x, y, r * 1.3)
        glow.addColorStop(0, "rgba(147,119,255," + (0.31 + orb.level * 0.32) + ")")
        glow.addColorStop(1, "rgba(147,119,255,0)")
        ctx.fillStyle = glow
        ctx.fillRect(0, 0, width, height)
        ctx.save()
        ctx.beginPath()
        ctx.arc(x, y, r, 0, 2 * Math.PI)
        ctx.clip()
        const water = ctx.createRadialGradient(x - r * 0.3, y - r * 0.65, 0, x, y, r * 1.28)
        water.addColorStop(0, "rgba(198,141,255,0.82)")
        water.addColorStop(0.39, "rgba(104,52,207,0.72)")
        water.addColorStop(0.69, "rgba(38,13,91,0.80)")
        water.addColorStop(1, "rgba(164,89,255,0.9)")
        ctx.fillStyle = water
        ctx.fillRect(0, 0, width, height)
        const layers = orb.simple ? 3 : 5
        const steps = orb.simple ? 32 : 64
        const ribbon = ctx.createLinearGradient(x - r, y, x + r, y)
        ribbon.addColorStop(0, "rgba(126,61,247,0.1)")
        ribbon.addColorStop(0.54, "rgba(193,117,255,0.54)")
        ribbon.addColorStop(1, "rgba(122,48,231,0.14)")
        for (let i = 0; i < layers; i++) {
            const ordinate = u => y + r * (-0.58 + i * 1.16 / (layers - 1))
                + r * (0.15 + orb.level * 0.12) * Math.sin(u * 8.5 + i * 0.7 - phase)
                - (u - 0.5) * r * 0.16 * orb.inclination * orb.speechMotion
            ctx.beginPath()
            for (let j = 0; j <= steps; j++) {
                const u = j / steps
                const px = x - r + 2 * r * u
                if (j === 0) ctx.moveTo(px, ordinate(u))
                else ctx.lineTo(px, ordinate(u))
            }
            ctx.strokeStyle = "rgba(220,174,255,0.76)"
            ctx.lineWidth = Math.max(1, r / 85)
            ctx.stroke()
            for (let j = steps; j >= 0; j--) {
                const u = j / steps
                ctx.lineTo(x - r + 2 * r * u, ordinate(u) + r * 0.19 * Math.sin(Math.PI * u))
            }
            ctx.closePath()
            ctx.fillStyle = ribbon
            ctx.fill()
        }
        ctx.restore()
        ctx.beginPath()
        ctx.arc(x, y, r, 0, Math.PI * 2)
        ctx.strokeStyle = orb.contour
        ctx.lineWidth = 1
        ctx.stroke()
    }
}
