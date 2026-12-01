import QtQuick
import Opela.Config
import Opela.Shell
import Opela.Style

// Barre des tâches, sur le bord de l'écran choisi dans les réglages : le lanceur (au début ou au
// centre) et l'horloge à l'autre bout. Flottante, elle est détachée des bords ; sinon elle les touche.
// Sur un bord vertical, la barre est une colonne et l'horloge est resserrée.
Window {
    id: root
    readonly property bool floating: DesktopSettings.floatingPanel
    readonly property bool centered: DesktopSettings.taskbarAlignment !== "left"
    readonly property bool vertical: ShellState.panelVertical
    readonly property int gap: ShellState.panelGap

    visible: false
    color: "transparent"
    // La zone réservée à l'écran suit l'épaisseur de la barre (cf. layer_window.cpp). L'autre
    // dimension est imposée par le compositeur, qui étire la barre le long du bord.
    width: vertical ? ShellState.panelThickness : Screen.width
    height: vertical ? Screen.height : ShellState.panelThickness

    Rectangle {
        anchors { fill: parent; margins: root.gap }
        radius: root.floating ? Theme.radius + 4 : 0
        color: Theme.surface
        border.color: Theme.border
        border.width: root.floating ? 1 : 0

        // Barre collée au bord : seul un filet la sépare du bureau, du côté du bureau.
        Rectangle {
            visible: !root.floating
            width: root.vertical ? 1 : parent.width
            height: root.vertical ? parent.height : 1
            x: ShellState.panelEdge === DesktopSettings.LEFT ? parent.width - 1 : 0
            y: ShellState.panelEdge === DesktopSettings.TOP ? parent.height - 1 : 0
            color: Theme.border
        }

        // Un clic ailleurs sur la barre ferme les menus.
        MouseArea {
            anchors.fill: parent
            acceptedButtons: Qt.AllButtons
            onClicked: ShellState.closeMenus()
        }

        // Élément 1 : bouton lanceur (grille de 3x3 points)
        Rectangle {
            id: launcher
            x: root.vertical ? Math.round((parent.width - width) / 2)
                             : (root.centered ? Math.round((parent.width - width) / 2) : 8)
            y: !root.vertical ? Math.round((parent.height - height) / 2)
                              : (root.centered ? Math.round((parent.height - height) / 2) : 8)
            width: 36
            height: 36
            radius: Theme.radius - 2
            color: ShellState.openMenu === "start" ? Theme.surfaceSelected
                 : launcherMouse.containsMouse ? Theme.surfaceHover : "transparent"

            Grid {
                anchors.centerIn: parent
                columns: 3
                spacing: 4
                Repeater {
                    model: 9
                    Rectangle { width: 5; height: 5; radius: 2.5; color: Theme.accent }
                }
            }

            MouseArea {
                id: launcherMouse
                anchors.fill: parent
                hoverEnabled: true
                onClicked: ShellState.toggleStartMenu()
            }
        }

        // Élément 2 : horloge
        Clock {
            compact: root.vertical
            anchors.right: root.vertical ? undefined : parent.right
            anchors.rightMargin: 16
            anchors.verticalCenter: root.vertical ? undefined : parent.verticalCenter
            anchors.horizontalCenter: root.vertical ? parent.horizontalCenter : undefined
            anchors.bottom: root.vertical ? parent.bottom : undefined
            anchors.bottomMargin: 16
        }
    }
}
