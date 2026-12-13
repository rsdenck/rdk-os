import "."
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
    readonly property real breathe: 1 + Math.sin(orb.phase * 0.8) * (orb.active ? 0.03 : 0.018)
        + (orb.active ? orb.level * 0.06 : Math.sin(orb.phase * 0.55) * 0.006)
    transform: [
        Scale { origin.x: orb.width / 2; origin.y: orb.height / 2; xScale: orb.breathe; yScale: orb.breathe },
        Translate { y: Math.sin(orb.phase) * (2 + 5 * orb.speechMotion) }
    ]
    Behavior on speechMotion {
        enabled: orb.animate
        NumberAnimation { duration: 220; easing.type: Easing.OutSine }
    }
    readonly property bool active: voiceState !== "Repouso"
    readonly property real level: voiceState === "Ouvindo" ? inputLevel
        : voiceState === "Falando" ? outputLevel : 0
    readonly property color contour: voiceState === "AguardandoAprovacao" ? "#FFD28C"
        : voiceState === "Falha" ? "#F2A1D4" : Theme.contour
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
        running: orb.animate && orb.visible
        onTriggered: orb.phase = (orb.phase + (orb.voiceState === "Repouso" ? 0.012
            : orb.voiceState === "Executando" ? 0.13 : 0.05) + orb.level * 0.09) % (Math.PI * 2)
    }
    Connections { target: Theme; function onOrangeChanged() { orb.requestPaint() } }
    onPaint: {
        const ctx = getContext("2d"), x = width / 2, y = height / 2
        const pulse = orb.animate && (orb.voiceState === "Executando" || orb.voiceState === "Falha")
            ? 1 + Math.sin(orb.phase * 3) * 0.018 : 1
        const r = Math.min(x, y) * 0.81 * pulse
        if (r <= 0) return
        ctx.clearRect(0, 0, width, height)
        if (orb.animate) {
            ctx.beginPath()
            ctx.arc(x, y, r * 1.06, 0, Math.PI * 2)
            ctx.strokeStyle = Theme.tint("rgba(180,150,255,0.10)")
            ctx.lineWidth = 1
            ctx.stroke()
            const ang = orb.phase * 1.2
            const sx = x + Math.cos(ang) * r * 1.06
            const sy = y + Math.sin(ang) * r * 1.06
            const sat = Math.max(1.4, r * 0.045)
            ctx.beginPath()
            ctx.arc(sx, sy, sat, 0, Math.PI * 2)
            ctx.fillStyle = Theme.tint("rgba(232,208,255,0.92)")
            ctx.fill()
            ctx.beginPath()
            ctx.arc(x, y, r * 1.06, ang - 0.5, ang - 0.06)
            ctx.strokeStyle = Theme.tint("rgba(210,180,255,0.45)")
            ctx.lineWidth = 1.2
            ctx.stroke()
        }
        if (orb.active && orb.animate) {
            const rings = orb.simple ? 3 : 5
            for (let k = 0; k < rings; k++) {
                const t = ((orb.phase / (Math.PI * 2)) + k / rings) % 1
                const rr = r * (1 + t * 0.22)
                const alpha = (1 - t) * (0.16 + orb.level * 0.5)
                ctx.beginPath()
                ctx.arc(x, y, rr, 0, Math.PI * 2)
                ctx.strokeStyle = Theme.tint("rgba(196,158,255,") + Math.max(0, alpha) + ")"
                ctx.lineWidth = 1.6 + orb.level * 1.8
                ctx.stroke()
            }
        }
        const glow = ctx.createRadialGradient(x, y, r * 0.75, x, y, r * 1.3)
        glow.addColorStop(0, Theme.tint("rgba(147,119,255,") + (0.31 + orb.level * 0.32) + ")")
        glow.addColorStop(1, Theme.tint("rgba(147,119,255,0)"))
        ctx.fillStyle = glow
        ctx.fillRect(0, 0, width, height)
        ctx.save()
        ctx.beginPath()
        ctx.arc(x, y, r, 0, 2 * Math.PI)
        ctx.clip()
        const water = ctx.createRadialGradient(x - r * 0.3, y - r * 0.65, 0, x, y, r * 1.28)
        water.addColorStop(0, Theme.tint("rgba(198,141,255,0.82)"))
        water.addColorStop(0.39, Theme.tint("rgba(104,52,207,0.72)"))
        water.addColorStop(0.69, Theme.tint("rgba(38,13,91,0.80)"))
        water.addColorStop(1, Theme.tint("rgba(164,89,255,0.9)"))
        ctx.fillStyle = water
        ctx.fillRect(0, 0, width, height)
        const layers = orb.simple ? 3 : 5
        const steps = orb.simple ? 32 : 64
        const ribbon = ctx.createLinearGradient(x - r, y, x + r, y)
        ribbon.addColorStop(0, Theme.tint("rgba(126,61,247,0.1)"))
        ribbon.addColorStop(0.54, Theme.tint("rgba(193,117,255,0.54)"))
        ribbon.addColorStop(1, Theme.tint("rgba(122,48,231,0.14)"))
        for (let i = 0; i < layers; i++) {
            const ordinate = u => y + r * (-0.58 + i * 1.16 / (layers - 1))
                + r * (0.15 + orb.level * 0.12) * Math.sin(u * 8.5 + i * 0.7 - phase)
                - (u - 0.5) * r * 0.16 * orb.inclination * (0.35 + orb.speechMotion)
            ctx.beginPath()
            for (let j = 0; j <= steps; j++) {
                const u = j / steps
                const px = x - r + 2 * r * u
                if (j === 0) ctx.moveTo(px, ordinate(u))
                else ctx.lineTo(px, ordinate(u))
            }
            ctx.strokeStyle = Theme.tint("rgba(220,174,255,0.76)")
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
