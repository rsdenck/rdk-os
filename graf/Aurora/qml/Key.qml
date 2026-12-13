import QtQuick
import QtQuick.Controls
Button {
 id:b
 property bool lit:false
 implicitHeight:38;implicitWidth:130
 contentItem:Txt{text:b.text;horizontalAlignment:Text.AlignHCenter;font.pixelSize:14}
 background:Rectangle{radius:9;color:b.down?"#55ffffff":b.hovered?"#25ffffff":b.lit?"#38ff8425":"#0dffffff";border.color:b.visualFocus||b.lit?"#ff903b":"#20ffffff"}
}
