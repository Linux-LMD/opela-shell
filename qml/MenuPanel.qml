import QtQuick
import Opela.Style

// Menu simple : une liste d'entrées { key, label }, à la souris ou au clavier
// (flèches, Entrée, Échap). Sa position est fixée par le parent.
Rectangle {
    id: root
    property var entries: []
    property int currentIndex: -1
    signal triggered(string key)
    signal dismissed()

    width: 240
    height: column.implicitHeight + 16
    radius: Theme.radius
    color: Theme.sidebar
    border.color: Theme.border
    border.width: 1

    // À appeler à chaque ouverture.
    function activate() {
        currentIndex = -1
        forceActiveFocus()
    }
    function move(step) {
        const count = entries.length
        currentIndex = currentIndex < 0 ? (step > 0 ? 0 : count - 1)
                                        : (currentIndex + step + count) % count
    }

    Keys.onDownPressed: move(1)
    Keys.onUpPressed: move(-1)
    Keys.onEscapePressed: dismissed()
    Keys.onPressed: event => {
        if ((event.key === Qt.Key_Return || event.key === Qt.Key_Enter
             || event.key === Qt.Key_Space) && currentIndex >= 0) {
            event.accepted = true
            triggered(entries[currentIndex].key)
        }
    }

    // Retient les clics sur les marges, pour qu'ils n'atteignent pas ce qui est dessous.
    MouseArea {
        anchors.fill: parent
        acceptedButtons: Qt.AllButtons
    }

    Column {
        id: column
        x: 8
        y: 8
        width: parent.width - 16

        Repeater {
            model: root.entries
            delegate: Rectangle {
                id: entry
                required property int index
                required property var modelData

                width: column.width
                height: 36
                radius: Theme.radius - 6
                color: root.currentIndex === index ? Theme.surfaceSelected : "transparent"

                Text {
                    anchors { fill: parent; leftMargin: Theme.spacing; rightMargin: Theme.spacing }
                    text: entry.modelData.label
                    color: Theme.text
                    font.family: Theme.fontFamily
                    font.pixelSize: Theme.fontSizeBody
                    verticalAlignment: Text.AlignVCenter
                    elide: Text.ElideRight
                }

                MouseArea {
                    anchors.fill: parent
                    hoverEnabled: true
                    onEntered: root.currentIndex = entry.index
                    onExited: if (root.currentIndex === entry.index) root.currentIndex = -1
                    onClicked: root.triggered(entry.modelData.key)
                }
            }
        }
    }
}
