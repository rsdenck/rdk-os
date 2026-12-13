import QtQuick
import QtTest
import "../qml" as Aurora
TestCase {
    name: "AuroraThemes"
    when: windowShown
    function cleanup() { Aurora.Theme.select("original") }
    function test_original_exact_palette() {
        compare(Aurora.Theme.name, "original")
        compare(Aurora.Theme.tint("rgba(138,77,255,0.2)"), "rgba(138,77,255,0.2)")
    }
    function test_orange_preserves_alpha() {
        verify(Aurora.Theme.select("laranja"))
        verify(Aurora.Theme.orange)
        compare(Aurora.Theme.tint("rgba(138,77,255,0.2)"), "rgba(203,88,46,0.2)")
        verify(!Aurora.Theme.select("invalid"))
        compare(Aurora.Theme.name, "laranja")
    }
    function test_desktop_loads_both_themes() {
        let component = Qt.createComponent("../qml/Main.qml")
        compare(component.status, Component.Ready, component.errorString())
        let desktop = component.createObject(null)
        verify(desktop !== null)
        verify(Aurora.Theme.select("laranja"))
        wait(150)
        grabImage(desktop.contentItem).save("/tmp/rdk-aurora-laranja.png")
        verify(Aurora.Theme.select("original"))
        wait(150)
        grabImage(desktop.contentItem).save("/tmp/rdk-aurora-original.png")
        desktop.destroy()
    }
}
