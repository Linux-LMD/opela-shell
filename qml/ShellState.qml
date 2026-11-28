pragma Singleton
import QtQuick

// État partagé entre les fenêtres du shell.
QtObject {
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
