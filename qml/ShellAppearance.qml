import QtQuick
import Opela.Config
import Opela.Style

// Reporte en direct le thème et l'accent des réglages dans le thème partagé du shell.
Item {
    id: root
    // Thème « auto » : clair de dayStart à dayEnd, heure locale.
    readonly property int dayStart: 7
    readonly property int dayEnd: 19
    property int hour: new Date().getHours()
    readonly property bool dark: DesktopSettings.themeMode === "dark"
        || (DesktopSettings.themeMode === "auto" && (hour < dayStart || hour >= dayEnd))

    visible: false

    Binding { target: Theme; property: "dark"; value: root.dark }
    Binding { target: Theme; property: "accentKey"; value: DesktopSettings.accent }

    Timer {
        interval: 30000
        running: DesktopSettings.themeMode === "auto"
        repeat: true
        triggeredOnStart: true
        onTriggered: root.hour = new Date().getHours()
    }
}
