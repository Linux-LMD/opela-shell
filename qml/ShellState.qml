pragma Singleton
import QtQuick
import Opela.Config
import Opela.Style

// État partagé entre les fenêtres du shell.
QtObject {
    // Barre des tâches : bord de l'écran et épaisseur (barre flottante : marge de 8 px de chaque côté).
    readonly property int panelEdge: DesktopSettings.panelEdge
    readonly property bool panelVertical: panelEdge === DesktopSettings.LEFT
                                          || panelEdge === DesktopSettings.RIGHT
    readonly property int panelGap: DesktopSettings.floatingPanel ? 8 : 0
    readonly property int panelThickness: Theme.panelHeight + 2 * panelGap

    property string openMenu: ""          // "" (aucun), "start" ou "context"
    property point contextPosition        // clic droit, repère de l'écran

    signal selectAllRequested()           // « Tout sélectionner » du menu contextuel

    function toggleStartMenu() {
        openMenu = openMenu === "start" ? "" : "start"
    }
    function openContextMenu(x, y) {
        contextPosition = Qt.point(x, y)
        openMenu = "context"
    }
    function closeMenus() {
        openMenu = ""
    }
}
