import QtQuick 2.15
import QtQuick.Controls 2.15

Button {
    id: control
    property bool selected: false
    property int textSize: 14
    property color accent: "#ff782b"
    hoverEnabled: true
    activeFocusOnTab: true
    font.pixelSize: textSize
    background: Rectangle {
        radius: 8
        color: control.down ? "#45454b" : control.hovered || control.selected ? "#303640" : "transparent"
        border.width: control.visualFocus || control.selected ? 1 : 0
        border.color: control.accent
    }
    contentItem: Text {
        text: control.text
        font: control.font
        color: control.enabled ? "#f3f7fc" : "#81909f"
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
        elide: Text.ElideRight
    }
}
