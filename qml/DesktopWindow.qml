import QtQuick
import Opela.Config
import Opela.Shell
import Opela.Style

// Bureau : icônes, sélection (clic, Ctrl+clic, glisser) et ouverture (double-clic, Entrée).
Window {
    id: root
    visible: false          // affiché par C++ après configuration layer-shell
    readonly property var wallpaper: Theme.wallpaper(DesktopSettings.wallpaper)
    color: wallpaper.bottom

    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            GradientStop { position: 0.0; color: root.wallpaper.top }
            GradientStop { position: 1.0; color: root.wallpaper.bottom }
        }
    }

    ShellAppearance {}

    // app / argument : application lancée à l'ouverture de l'icône.
    ListModel {
        id: icons
        ListElement { label: "Dossier personnel"; glyph: "⌂"; tint: "#7c9cff"; app: "files"; argument: "home"; selected: false }
        ListElement { label: "Documents";         glyph: "▤"; tint: "#5ad1a6"; app: "files"; argument: "documents"; selected: false }
        ListElement { label: "Terminal";          glyph: ">_"; tint: "#f5a65b"; app: "terminal"; argument: ""; selected: false }
        ListElement { label: "Corbeille";         glyph: "⌫"; tint: "#e0707a"; app: "files"; argument: "trash"; selected: false }
    }

    // Sélectionne les icônes pour lesquelles predicate(index) est vrai, désélectionne les autres.
    function selectWhere(predicate) {
        for (let i = 0; i < icons.count; ++i)
            icons.setProperty(i, "selected", predicate(i))
    }

    function openIcon(index) {
        const icon = icons.get(index)
        AppLauncher.launch(icon.app, icon.argument ? [icon.argument] : [])
    }

    function intersectsSelectionBox(index) {
        const item = grid.itemAtIndex(index)
        if (!item)
            return false
        const pos = item.mapToItem(selectionBox.parent, 0, 0)
        const inset = 4  // marge entre la cellule et la surbrillance de l'icône
        return selectionBox.x < pos.x + item.width - inset
            && selectionBox.x + selectionBox.width > pos.x + inset
            && selectionBox.y < pos.y + item.height - inset
            && selectionBox.y + selectionBox.height > pos.y + inset
    }

    Connections {
        target: ShellState
        function onSelectAllRequested() { root.selectWhere(() => true) }
    }

    // Échap : désélectionner ; Ctrl+A : tout sélectionner ; Entrée : ouvrir la sélection.
    Item {
        id: keyboard
        focus: true
        Keys.onEscapePressed: root.selectWhere(() => false)
        Keys.onPressed: event => {
            if (event.key === Qt.Key_A && (event.modifiers & Qt.ControlModifier)) {
                root.selectWhere(() => true)
            } else if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter) {
                for (let i = 0; i < icons.count; ++i)
                    if (icons.get(i).selected)
                        root.openIcon(i)
            } else {
                return
            }
            event.accepted = true
        }
    }

    // Fond du bureau : un glisser (bouton gauche) trace la zone de sélection, ajoutée à la
    // sélection existante avec Ctrl ; un clic droit ouvre le menu contextuel. Déclaré avant la
    // grille, pour que les icônes reçoivent leurs clics gauches en priorité.
    MouseArea {
        id: selectionArea
        property point origin
        property point current
        property var kept: []    // icônes déjà sélectionnées au début d'un Ctrl+glisser

        function clamped(x, y) {
            return Qt.point(Math.max(0, Math.min(x, width)), Math.max(0, Math.min(y, height)))
        }

        anchors.fill: parent
        acceptedButtons: Qt.LeftButton | Qt.RightButton
        onPressed: mouse => {
            if (mouse.button === Qt.RightButton) {
                if (!(mouse.buttons & Qt.LeftButton))
                    ShellState.openContextMenu(mouse.x, mouse.y)
                return
            }
            ShellState.closeMenus()
            keyboard.forceActiveFocus()
            origin = clamped(mouse.x, mouse.y)
            current = origin
            const add = (mouse.modifiers & Qt.ControlModifier) !== 0
            const previous = []
            for (let i = 0; i < icons.count; ++i)
                previous.push(add && icons.get(i).selected)
            kept = previous
            root.selectWhere(i => kept[i])
        }
        onPositionChanged: mouse => {
            if (!(mouse.buttons & Qt.LeftButton))
                return
            current = clamped(mouse.x, mouse.y)
            root.selectWhere(i => kept[i] || root.intersectsSelectionBox(i))
        }
    }

    // Colonne d'icônes en haut à gauche, comme un bureau classique.
    GridView {
        id: grid
        anchors { top: parent.top; left: parent.left; bottom: parent.bottom; margins: 24 }
        anchors.bottomMargin: 72   // au-dessus de la barre
        width: cellWidth
        cellWidth: 104
        cellHeight: 112
        flow: GridView.FlowTopToBottom
        interactive: false
        keyNavigationEnabled: false
        model: icons
        delegate: DesktopIcon {
            required property int index
            required property string label
            required property string glyph
            required property color tint
            required selected
            text: label
            symbol: glyph
            accentColor: tint
            onPressed: modifiers => {
                ShellState.closeMenus()
                keyboard.forceActiveFocus()
                if (modifiers & Qt.ControlModifier)
                    icons.setProperty(index, "selected", !selected)
                else
                    root.selectWhere(i => i === index)
            }
            onActivated: root.openIcon(index)
        }
    }

    // Zone de sélection, dessinée par-dessus les icônes.
    Rectangle {
        id: selectionBox
        visible: (selectionArea.pressedButtons & Qt.LeftButton) !== 0
                 && (width > 0 || height > 0)
        x: Math.min(selectionArea.origin.x, selectionArea.current.x)
        y: Math.min(selectionArea.origin.y, selectionArea.current.y)
        width: Math.abs(selectionArea.current.x - selectionArea.origin.x)
        height: Math.abs(selectionArea.current.y - selectionArea.origin.y)
        color: Theme.wallpaperSelected
        border.color: Theme.wallpaperAccent
        border.width: 1
    }
}
