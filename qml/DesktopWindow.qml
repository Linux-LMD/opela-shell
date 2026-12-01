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

    // app / argument : application lancée à l'ouverture de l'icône ; key : identifiant stable de
    // l'icône ; col / row : sa case sur la grille (-1 : pas encore placée).
    ListModel {
        id: icons
        ListElement { key: "home";      label: "Dossier personnel"; glyph: "⌂"; tint: "#7c9cff"; app: "files"; argument: "home"; selected: false; col: -1; row: -1 }
        ListElement { key: "documents"; label: "Documents";         glyph: "▤"; tint: "#5ad1a6"; app: "files"; argument: "documents"; selected: false; col: -1; row: -1 }
        ListElement { key: "terminal";  label: "Terminal";          glyph: ">_"; tint: "#f5a65b"; app: "terminal"; argument: ""; selected: false; col: -1; row: -1 }
        ListElement { key: "trash";     label: "Corbeille";         glyph: "⌫"; tint: "#e0707a"; app: "files"; argument: "trash"; selected: false; col: -1; row: -1 }
    }

    // Grille d'accueil des icônes : une icône par case, posée où l'utilisateur la dépose.
    readonly property int cellWidth: 104
    readonly property int cellHeight: 112
    readonly property int columns: Math.max(1, Math.floor(area.width / cellWidth))
    readonly property int rows: Math.max(1, Math.floor(area.height / cellHeight))
    property bool placed: false         // vrai une fois les positions enregistrées relues
    property int dropColumn: -1         // case visée pendant un glisser-déposer (-1 : aucune)
    property int dropRow: -1

    function isFree(column, row, except) {
        for (let i = 0; i < icons.count; ++i) {
            const icon = icons.get(i)
            if (i !== except && icon.col === column && icon.row === row)
                return false
        }
        return true
    }

    // Première case libre, de haut en bas puis de gauche à droite : l'ordre d'un bureau classique.
    function firstFree(except) {
        for (let c = 0; c < columns; ++c)
            for (let r = 0; r < rows; ++r)
                if (isFree(c, r, except))
                    return Qt.point(c, r)
        return null
    }

    // Case libre la plus proche de (column, row), dans les limites de la grille.
    function nearestFree(column, row, except) {
        const wantedColumn = Math.max(0, Math.min(column, columns - 1))
        const wantedRow = Math.max(0, Math.min(row, rows - 1))
        let best = null
        let bestDistance = Infinity
        for (let c = 0; c < columns; ++c) {
            for (let r = 0; r < rows; ++r) {
                const distance = (c - wantedColumn) ** 2 + (r - wantedRow) ** 2
                if (distance < bestDistance && isFree(c, r, except)) {
                    best = Qt.point(c, r)
                    bestDistance = distance
                }
            }
        }
        return best
    }

    // Case où tomberait l'icône glissée : sous son centre, ou la plus proche si elle est occupée.
    function dropCell(item, index) {
        const p = item.mapToItem(area, item.width / 2, item.height / 2)
        return nearestFree(Math.floor(p.x / cellWidth), Math.floor(p.y / cellHeight), index)
    }

    function placeIcon(index, cell) {
        icons.setProperty(index, "col", cell.x)
        icons.setProperty(index, "row", cell.y)
    }

    function savePositions() {
        const entries = []
        for (let i = 0; i < icons.count; ++i) {
            const icon = icons.get(i)
            entries.push(icon.key + " " + icon.col + " " + icon.row)
        }
        DesktopSettings.iconPositions = entries
    }

    // Place les icônes sans case ou hors de la grille (écran réduit, barre déplacée) sur la case libre
    // la plus proche. Les autres ne bougent pas. Le résultat n'est enregistré qu'au prochain dépôt.
    function arrange() {
        if (!placed)
            return
        const misplaced = []
        const taken = new Set()
        for (let i = 0; i < icons.count; ++i) {
            const icon = icons.get(i)
            const key = icon.col + "," + icon.row
            const inside = icon.col >= 0 && icon.row >= 0 && icon.col < columns && icon.row < rows
            if (inside && !taken.has(key)) {
                taken.add(key)
            } else {
                misplaced.push(i)
                icons.setProperty(i, "col", -1)
                icons.setProperty(i, "row", -1)
            }
        }
        for (const i of misplaced) {
            const wanted = savedCell(icons.get(i).key)
            const cell = wanted ? nearestFree(wanted.x, wanted.y, i) : firstFree(i)
            if (cell)
                placeIcon(i, cell)
        }
    }

    // Case enregistrée pour une clé (« clé colonne ligne » dans DesktopSettings.iconPositions ; pas de
    // virgule, que le format INI des listes réserve comme séparateur).
    function savedCell(key) {
        for (const entry of DesktopSettings.iconPositions) {
            const parts = entry.split(" ")
            if (parts.length === 3 && parts[0] === key && !isNaN(parts[1]) && !isNaN(parts[2]))
                return Qt.point(parseInt(parts[1]), parseInt(parts[2]))
        }
        return null
    }

    // La taille de la zone n'est connue qu'une fois la fenêtre configurée par le compositeur.
    function restorePositions() {
        if (placed || area.width <= 0 || area.height <= 0)
            return
        for (let i = 0; i < icons.count; ++i) {
            const cell = savedCell(icons.get(i).key)
            if (cell)
                placeIcon(i, cell)
        }
        placed = true
        arrange()
    }

    onColumnsChanged: arrange()
    onRowsChanged: arrange()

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
        const item = repeater.itemAt(index)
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

    // Zone des icônes : toute la surface libre, sans la place de la barre.
    Item {
        id: area
        anchors { top: parent.top; left: parent.left; right: parent.right; bottom: parent.bottom; margins: 24 }
        // Ce calque ignore la zone réservée : on laisse la place de la barre sur son bord.
        anchors.topMargin: ShellState.panelEdge === DesktopSettings.TOP ? ShellState.panelThickness + 8 : 24
        anchors.leftMargin: ShellState.panelEdge === DesktopSettings.LEFT ? ShellState.panelThickness + 8 : 24
        anchors.rightMargin: ShellState.panelEdge === DesktopSettings.RIGHT ? ShellState.panelThickness + 8 : 24
        anchors.bottomMargin: ShellState.panelEdge === DesktopSettings.BOTTOM ? ShellState.panelThickness + 8 : 24
        onWidthChanged: root.restorePositions()
        onHeightChanged: root.restorePositions()

        // Repère la case d'arrivée pendant un glisser-déposer.
        Rectangle {
            visible: root.dropColumn >= 0
            x: root.dropColumn * root.cellWidth + 4
            y: root.dropRow * root.cellHeight + 4
            width: root.cellWidth - 8
            height: root.cellHeight - 8
            radius: Theme.radius
            color: "transparent"
            border.color: Theme.wallpaperAccent
            border.width: 2
        }

        Repeater {
            id: repeater
            model: icons
            delegate: Item {
                id: cell
                required property int index
                required property string label
                required property string glyph
                required property color tint
                required property bool selected
                required property int col
                required property int row
                visible: col >= 0
                x: col * root.cellWidth
                y: row * root.cellHeight
                width: root.cellWidth
                height: root.cellHeight
                z: icon.dragging ? 10 : 0   // l'icône glissée passe au-dessus des autres

                DesktopIcon {
                    id: icon
                    text: cell.label
                    symbol: cell.glyph
                    accentColor: cell.tint
                    selected: cell.selected
                    onPressed: modifiers => {
                        ShellState.closeMenus()
                        keyboard.forceActiveFocus()
                        if (modifiers & Qt.ControlModifier)
                            icons.setProperty(cell.index, "selected", !cell.selected)
                        else
                            root.selectWhere(i => i === cell.index)
                    }
                    onActivated: root.openIcon(cell.index)
                    onDraggingChanged: if (dragging) settle.stop()
                    onDragMoved: {
                        const target = root.dropCell(icon, cell.index)
                        root.dropColumn = target ? target.x : -1
                        root.dropRow = target ? target.y : -1
                    }
                    onDropped: {
                        const target = root.dropCell(icon, cell.index)
                        root.dropColumn = -1
                        root.dropRow = -1
                        // L'icône reste où on l'a lâchée, puis glisse jusqu'à sa case.
                        const absoluteX = cell.x + icon.x
                        const absoluteY = cell.y + icon.y
                        if (target && (target.x !== cell.col || target.y !== cell.row)) {
                            root.placeIcon(cell.index, target)
                            root.savePositions()
                        }
                        icon.x = absoluteX - cell.x
                        icon.y = absoluteY - cell.y
                        settle.restart()
                    }
                }

                ParallelAnimation {
                    id: settle
                    NumberAnimation { target: icon; property: "x"; to: 0; duration: 140; easing.type: Easing.OutCubic }
                    NumberAnimation { target: icon; property: "y"; to: 0; duration: 140; easing.type: Easing.OutCubic }
                }
            }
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
