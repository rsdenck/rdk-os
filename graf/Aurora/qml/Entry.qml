import QtQuick
import QtQuick.Controls
TextField {
 color:"white";placeholderTextColor:"#a8b3c4";font.pixelSize:15;leftPadding:14;selectByMouse:true
 background:Rectangle{radius:11;color:"#66070c12";border.color:parent.activeFocus?"#c4abff":"#40ffffff"}
}
