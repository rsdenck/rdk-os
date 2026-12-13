import QtQuick
Rectangle {
 radius: 19
 border.color: "#60d9e4f1"
 gradient: Gradient {
  GradientStop {position:0;color:"#e2363d46"}
  GradientStop {position:0.17;color:"#ed1c222a"}
  GradientStop {position:1;color:"#ec10141b"}
 }
 Rectangle {x:parent.radius;y:0;width:parent.width-2*x;height:1;color:"#77ffffff"}
}
