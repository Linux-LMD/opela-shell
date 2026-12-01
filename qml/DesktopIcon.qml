import QtQuick
import Opela.Shell
import Opela.Style

Item {
    id: root
    property string text
    property string symbol
    property color accentColor: Theme.wallpaperAccent
    property bool selected: false
    // Glisser-déposer : l'icône suit le pointeur, le parent décide de la place d'arrivée.
    readonly property bool dragging: dragHandler.active
    signal pressed(int modifiers)
    signal activated()
    signal dragMoved()
    signal dropped()

    opacity: dragging ? 0.85 : 1
    onXChanged: if (dragging) dragMoved()
    onYChanged: if (dragging) dragMoved()

    width: 104
    height: 112

    Rectangle {
        anchors.fill: parent
        anchors.margins: 4
        radius: Theme.radius
        color: root.selected ? Theme.wallpaperSelected
             : mouse.containsMouse ? Theme.wallpaperHover : "transparent"
    }

    Column {
        anchors.centerIn: parent
        spacing: 8

        Rectangle {
            anchors.horizontalCenter: parent.horizontalCenter
            width: 56
            height: 56
            radius: Theme.radius
            color: root.accentColor

            Text {
                anchors.centerIn: parent
                text: root.symbol
                color: "white"
                font.pixelSize: 26
                font.bold: true
            }
        }

        Text {
            width: 92
            text: root.text
            color: Theme.wallpaperText
            font.family: Theme.fontFamily
            font.pixelSize: Theme.fontSizeSmall
            horizontalAlignment: Text.AlignHCenter
            elide: Text.ElideRight
        }
    }

    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        onPressed: event => root.pressed(event.modifiers)
        onDoubleClicked: root.activated()
    }

    DragHandler {
        id: dragHandler
        acceptedButtons: Qt.LeftButton
        onActiveChanged: if (!active) root.dropped()
    }
}
