import QtQuick 2.15

Image {
    anchors.fill: parent
    source: typeof auroraBridge !== "undefined"
        ? "qrc:/rdk-aurora/desktop_fundo.png"
        : "../../../img/desktop_fundo.png"
    fillMode: Image.PreserveAspectCrop
}
