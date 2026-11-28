import QtQuick
import Opela.Config
import Opela.Style

Text {
    id: root
    property date now: new Date()

    text: Qt.formatDateTime(now, DesktopSettings.clockSeconds ? "ddd d MMM  HH:mm:ss"
                                                              : "ddd d MMM  HH:mm")
    color: Theme.text
    font.family: Theme.fontFamily
    font.pixelSize: Theme.fontSizeBody

    Timer {
        interval: 1000
        running: true
        repeat: true
        onTriggered: root.now = new Date()
    }
}
