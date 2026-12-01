import QtQuick
import Opela.Config
import Opela.Style

Text {
    id: root
    property date now: new Date()
    // Barre verticale : jour et heure sur deux lignes, sans le nom du jour ni les secondes.
    property bool compact: false

    text: compact ? Qt.formatDateTime(now, "d MMM\nHH:mm")
                  : Qt.formatDateTime(now, DesktopSettings.clockSeconds ? "ddd d MMM  HH:mm:ss"
                                                                        : "ddd d MMM  HH:mm")
    horizontalAlignment: Text.AlignHCenter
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
