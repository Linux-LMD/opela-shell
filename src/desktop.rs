//! Logique du bureau : icônes sur la grille, sélection (clic, Ctrl+clic, zone), glisser-déposer et
//! ouverture. L'affichage est dans `ui/desktop.slint` ; ce module tient le modèle.

use std::{path::PathBuf, rc::Rc};

use slint::{Color, ComponentHandle, Model, ModelRc, VecModel};

use opela::{
    launcher,
    settings::{self, PanelEdge},
    theme,
};

use crate::{
    grid::{self, Cell, Grid, Slot, CELL_HEIGHT, CELL_WIDTH},
    DesktopWindow, IconData,
};

/// Marge de la zone des icônes autour de l'écran, et distance à la barre sur son bord.
const MARGIN: i32 = 24;
const PANEL_CLEARANCE: i32 = 8;
/// Marge entre la cellule et la surbrillance de l'icône : la zone de sélection l'ignore.
const HIGHLIGHT_INSET: f32 = 4.0;

struct Icon {
    key: &'static str,
    label: &'static str,
    glyph: &'static str,
    tint: u32,
    /// Application lancée à l'ouverture de l'icône, et son argument.
    app: &'static str,
    argument: &'static str,
}

const ICONS: [Icon; 4] = [
    Icon {
        key: "home",
        label: "Dossier personnel",
        glyph: "⌂",
        tint: 0xFF7C9CFF,
        app: "files",
        argument: "home",
    },
    Icon {
        key: "documents",
        label: "Documents",
        glyph: "▤",
        tint: 0xFF5AD1A6,
        app: "files",
        argument: "documents",
    },
    Icon {
        key: "terminal",
        label: "Terminal",
        glyph: ">_",
        tint: 0xFFF5A65B,
        app: "terminal",
        argument: "",
    },
    Icon {
        key: "trash",
        label: "Corbeille",
        glyph: "⌫",
        tint: 0xFFE0707A,
        app: "files",
        argument: "trash",
    },
];

/// Marges de la zone des icônes : ce calque ignore la zone réservée, on laisse donc la place de la
/// barre sur son bord. Ordre : haut, gauche, droite, bas.
#[must_use]
pub fn insets(edge: PanelEdge, floating: bool) -> [i32; 4] {
    let panel = theme::panel_thickness(floating) + PANEL_CLEARANCE;
    let pick = |e: PanelEdge| if edge == e { panel } else { MARGIN };
    [
        pick(PanelEdge::Top),
        pick(PanelEdge::Left),
        pick(PanelEdge::Right),
        pick(PanelEdge::Bottom),
    ]
}

pub struct Desktop {
    window: slint::Weak<DesktopWindow>,
    model: Rc<VecModel<IconData>>,
    slots: Vec<Slot>,
    selected: Vec<bool>,
    /// Icônes déjà sélectionnées au début d'un Ctrl+glisser.
    kept: Vec<bool>,
    saved: Vec<String>,
    config_path: PathBuf,
    grid: Option<Grid>,
    insets: [i32; 4],
}

impl Desktop {
    pub fn new(window: &DesktopWindow, config_path: PathBuf) -> Self {
        let model = Rc::new(VecModel::default());
        window.set_icons(ModelRc::from(Rc::clone(&model)));
        let slots: Vec<Slot> = ICONS
            .iter()
            .map(|i| Slot {
                key: i.key.to_owned(),
                cell: None,
            })
            .collect();
        Self {
            window: window.as_weak(),
            model,
            selected: vec![false; slots.len()],
            kept: vec![false; slots.len()],
            slots,
            saved: Vec::new(),
            config_path,
            grid: None,
            insets: [MARGIN; 4],
        }
    }

    /// Réglages relus : nouvelles cases enregistrées et nouvelles marges (barre déplacée).
    pub fn apply_settings(
        &mut self,
        saved: &[String],
        edge: PanelEdge,
        floating: bool,
        window_size: (u32, u32),
    ) {
        self.saved = saved.to_vec();
        self.insets = insets(edge, floating);
        if let Some(window) = self.window.upgrade() {
            let [top, left, right, bottom] = self.insets;
            window.set_inset_top(top as f32);
            window.set_inset_left(left as f32);
            window.set_inset_right(right as f32);
            window.set_inset_bottom(bottom as f32);
        }
        self.resize(window_size);
    }

    /// La taille de la zone n'est connue qu'une fois la fenêtre configurée par le compositeur.
    pub fn resize(&mut self, (width, height): (u32, u32)) {
        let [top, left, right, bottom] = self.insets;
        let (area_width, area_height) = (width as i32 - left - right, height as i32 - top - bottom);
        if area_width <= 0 || area_height <= 0 {
            return;
        }
        self.grid = Some(Grid::fitting(area_width, area_height));
        self.rearrange();
    }

    fn rearrange(&mut self) {
        if let Some(grid) = self.grid {
            grid::arrange(grid, &mut self.slots, &self.saved);
            self.sync();
        }
    }

    fn icon_data(&self, i: usize) -> IconData {
        let icon = &ICONS[i];
        let (col, row) = self.slots[i].cell.unwrap_or((-1, -1));
        IconData {
            key: icon.key.into(),
            label: icon.label.into(),
            glyph: icon.glyph.into(),
            tint: Color::from_argb_encoded(icon.tint),
            selected: self.selected[i],
            col,
            row,
        }
    }

    fn sync(&self) {
        for i in 0..ICONS.len() {
            let data = self.icon_data(i);
            if i < self.model.row_count() {
                self.model.set_row_data(i, data);
            } else {
                self.model.push(data);
            }
        }
    }

    fn select_where(&mut self, predicate: impl Fn(usize) -> bool) {
        for i in 0..self.selected.len() {
            self.selected[i] = predicate(i);
        }
        self.sync();
    }

    pub fn select_all(&mut self) {
        self.select_where(|_| true);
    }

    pub fn select_none(&mut self) {
        self.select_where(|_| false);
    }

    pub fn open_selection(&self) {
        for i in (0..ICONS.len()).filter(|&i| self.selected[i]) {
            self.open(i);
        }
    }

    pub fn open(&self, index: usize) {
        if let Some(icon) = ICONS.get(index) {
            let arguments: &[&str] = if icon.argument.is_empty() {
                &[]
            } else {
                &[icon.argument]
            };
            launcher::launch(icon.app, arguments);
        }
    }

    pub fn icon_pressed(&mut self, index: usize, ctrl: bool) {
        if index >= self.selected.len() {
            return;
        }
        if ctrl {
            self.selected[index] = !self.selected[index];
            self.sync();
        } else {
            self.select_where(|i| i == index);
        }
    }

    pub fn selection_started(&mut self, additive: bool) {
        self.kept = self.selected.iter().map(|&s| additive && s).collect();
        let kept = self.kept.clone();
        self.select_where(|i| kept[i]);
    }

    /// Zone tracée à la souris, dans le repère de la fenêtre.
    pub fn selection_changed(&mut self, x: f32, y: f32, width: f32, height: f32) {
        let [top, left, ..] = self.insets;
        let hits: Vec<bool> = (0..ICONS.len())
            .map(|i| {
                let Some((col, row)) = self.slots[i].cell else {
                    return false;
                };
                let icon_x = (left + col * CELL_WIDTH) as f32 + HIGHLIGHT_INSET;
                let icon_y = (top + row * CELL_HEIGHT) as f32 + HIGHLIGHT_INSET;
                let icon_width = CELL_WIDTH as f32 - 2.0 * HIGHLIGHT_INSET;
                let icon_height = CELL_HEIGHT as f32 - 2.0 * HIGHLIGHT_INSET;
                x < icon_x + icon_width
                    && x + width > icon_x
                    && y < icon_y + icon_height
                    && y + height > icon_y
            })
            .collect();
        let kept = self.kept.clone();
        self.select_where(|i| kept[i] || hits[i]);
    }

    fn target(&self, index: usize, x: f32, y: f32) -> Option<Cell> {
        grid::drop_cell(self.grid?, &self.slots, x, y, index)
    }

    /// Repère la case d'arrivée pendant un glisser-déposer.
    pub fn drag_moved(&self, index: usize, x: f32, y: f32) {
        let (col, row) = self.target(index, x, y).unwrap_or((-1, -1));
        if let Some(window) = self.window.upgrade() {
            window.set_drop_col(col);
            window.set_drop_row(row);
        }
    }

    pub fn dropped(&mut self, index: usize, x: f32, y: f32) {
        if let Some(window) = self.window.upgrade() {
            window.set_drop_col(-1);
            window.set_drop_row(-1);
        }
        let Some(target) = self.target(index, x, y) else {
            return;
        };
        if self.slots.get(index).is_none_or(|s| s.cell == Some(target)) {
            return;
        }
        self.slots[index].cell = Some(target);
        self.saved = grid::serialize(&self.slots);
        if let Err(error) = settings::save_icon_positions(&self.config_path, &self.saved) {
            tracing::warn!("positions des icônes non enregistrées : {error}");
        }
        self.sync();
    }
}
