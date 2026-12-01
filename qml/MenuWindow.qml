import QtQuick
import Opela.Config
import Opela.Shell

// Menu démarrer et menu contextuel du bureau. La fenêtre, transparente, couvre l'écran
// au-dessus de la barre : un clic en dehors du menu le ferme. Elle reçoit le clavier.
Window {
    id: root
    visible: ShellState.openMenu !== ""   // configurée en layer-shell par C++ avant sa 1re ouverture
    color: "transparent"

    function focusMenu() {
        if (ShellState.openMenu === "start")
            startMenu.activate()
        else if (ShellState.openMenu === "context")
            contextMenu.activate()
    }

    onActiveChanged: if (active) focusMenu()

    Connections {
        target: ShellState
        function onOpenMenuChanged() { root.focusMenu() }
    }

    MouseArea {
        anchors.fill: parent
        acceptedButtons: Qt.AllButtons
        onClicked: ShellState.closeMenus()
    }

    MenuPanel {
        id: startMenu
        visible: ShellState.openMenu === "start"
        // Contre la barre, au niveau du lanceur, qui suit son alignement. La fenêtre s'arrête
        // au bord de la barre : le menu se colle au bord opposé à celui de la barre.
        readonly property bool atStart: DesktopSettings.taskbarAlignment === "left"
        x: ShellState.panelVertical
           ? (ShellState.panelEdge === DesktopSettings.LEFT ? 4 : parent.width - width - 4)
           : (atStart ? 8 : Math.round((parent.width - width) / 2))
        y: !ShellState.panelVertical
           ? (ShellState.panelEdge === DesktopSettings.TOP ? 4 : parent.height - height - 4)
           : Math.max(8, Math.min(parent.height - height - 8,
                                  atStart ? 8 : Math.round((parent.height - 36) / 2)))
        entries: [
            { key: "files", label: "Fichiers" },
            { key: "terminal", label: "Terminal" },
            { key: "settings", label: "Réglages" }
        ]
        onDismissed: ShellState.closeMenus()
        onTriggered: key => {
            ShellState.closeMenus()
            AppLauncher.launch(key)
        }
    }

    MenuPanel {
        id: contextMenu
        visible: ShellState.openMenu === "context"
        // Au point cliqué, sans déborder de la zone au-dessus de la barre.
        x: Math.max(0, Math.min(ShellState.contextPosition.x, parent.width - width))
        y: Math.max(0, Math.min(ShellState.contextPosition.y, parent.height - height))
        entries: [
            { key: "files", label: "Ouvrir les fichiers" },
            { key: "terminal", label: "Ouvrir un terminal" },
            { key: "selectAll", label: "Tout sélectionner" },
            { key: "settings", label: "Réglages" }
        ]
        onDismissed: ShellState.closeMenus()
        onTriggered: key => {
            ShellState.closeMenus()
            if (key === "selectAll")
                ShellState.selectAllRequested()
            else
                AppLauncher.launch(key)
        }
    }
}
