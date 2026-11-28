import QtQuick
import Opela.Config
import Opela.Shell
import Opela.Style

// Barre des tâches en bas d'écran : le lanceur (à gauche ou au centre) et l'horloge à droite.
// Flottante, elle est détachée des bords ; sinon elle les touche.
Window {
    id: root
    readonly property bool floating: DesktopSettings.floatingPanel
    readonly property bool centered: DesktopSettings.taskbarAlignment !== "left"
    readonly property int gap: floating ? 8 : 0

    visible: false
    color: "transparent"
    // La zone réservée à l'écran suit cette hauteur (cf. layer_window.cpp).
    height: Theme.panelHeight + 2 * gap

    Rectangle {
        anchors { fill: parent; margins: root.gap }
        radius: root.floating ? Theme.radius + 4 : 0
        color: Theme.surface
        border.color: Theme.border
        border.width: root.floating ? 1 : 0

        // Barre collée au bord : seul un filet la sépare du bureau.
        Rectangle {
            visible: !root.floating
            width: parent.width
            height: 1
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
            anchors.verticalCenter: parent.verticalCenter
            x: root.centered ? Math.round((parent.width - width) / 2) : 8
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
            anchors { right: parent.right; verticalCenter: parent.verticalCenter; rightMargin: 16 }
        }
    }
}
