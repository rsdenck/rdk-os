pragma Singleton
import QtQuick
QtObject {
    property string name: "original"
    readonly property bool orange: name === "laranja"
    readonly property string label: orange ? "Aurora Laranja" : "Aurora Original"
    readonly property color contour: orange ? "#FFE0C2" : "#DDC8FF"
    function select(value) {
        if (value !== "original" && value !== "laranja") return false
        name = value
        return true
    }
    // Preserve original colors exactly; recolor only Aurora light layers.
    function tint(value) {
        if (!orange) return value
        return value.replace(/^rgba\((\d+),(\d+),(\d+),/, function(_, r, g, b) {
            return "rgba(" + Math.min(255, Math.round(Number(r) * 1.25 + 30)) + ","
                + Math.min(190, Math.round(Number(g) * 0.75 + 30)) + ","
                + Math.min(100, Math.round(Number(b) * 0.18)) + ","
        })
    }
}
