import QtQuick 2.15

// Componente de wallpaper animado RDK Aurora
// 3 camadas de ondas sinusoidais na metade inferior.
// Pausa quando reducedMotion=true.
Item {
    id: wallpaper
    anchors.fill: parent
    property bool reducedMotion: false
    property real fase1: 0
    property real fase2: 2 * Math.PI / 3
    property real fase3: 4 * Math.PI / 3
    property real amp1: 20
    property real amp2: 30
    property real amp3: 15
    property real freq1: 0.5
    property real freq2: 0.7
    property real freq3: 0.3

    Timer {
        id: wallpaperTimer
        interval: 16
        repeat: true
        running: wallpaper.visible && !wallpaper.reducedMotion
        onTriggered: {
            var t = (new Date()).getTime() / 1000
            onda1.y = wallpaper.height - 70 + Math.sin(t * freq1 * Math.PI * 2 + fase1) * amp1 * 0.75
            onda2.y = wallpaper.height - 60 + Math.sin(t * freq2 * Math.PI * 2 + fase2) * amp2 * 0.5
            onda3.y = wallpaper.height - 50 + Math.sin(t * freq3 * Math.PI * 2 + fase3) * amp3 * 0.25
        }
    }

    Rectangle { id: onda1; x: 50; y: wallpaper.height - 70; width: wallpaper.width - 100; height: 50; color: "#171B20" }
    Rectangle { id: onda2; x: 80; y: wallpaper.height - 60; width: wallpaper.width - 140; height: 40; color: "#14181E" }
    Rectangle { id: onda3; x: 100; y: wallpaper.height - 50; width: wallpaper.width - 180; height: 30; color: "#111520" }
}
