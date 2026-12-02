//! Grille d'accueil des icônes du bureau : une icône par case, posée où l'utilisateur la dépose.

use std::collections::HashSet;

pub const CELL_WIDTH: i32 = 104;
pub const CELL_HEIGHT: i32 = 112;

/// Case (colonne, ligne), comptée depuis le coin haut gauche de la grille.
pub type Cell = (i32, i32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Grid {
    pub columns: i32,
    pub rows: i32,
}

impl Grid {
    /// Grille tenant dans une zone de `width` x `height` pixels (au moins une case).
    #[must_use]
    pub fn fitting(width: i32, height: i32) -> Self {
        Self {
            columns: (width / CELL_WIDTH).max(1),
            rows: (height / CELL_HEIGHT).max(1),
        }
    }

    fn contains(self, (c, r): Cell) -> bool {
        (0..self.columns).contains(&c) && (0..self.rows).contains(&r)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slot {
    pub key: String,
    /// `None` : pas encore placée.
    pub cell: Option<Cell>,
}

fn is_free(slots: &[Slot], cell: Cell, except: Option<usize>) -> bool {
    slots
        .iter()
        .enumerate()
        .all(|(i, s)| Some(i) == except || s.cell != Some(cell))
}

/// Première case libre, de haut en bas puis de gauche à droite : l'ordre d'un bureau classique.
#[must_use]
pub fn first_free(grid: Grid, slots: &[Slot], except: Option<usize>) -> Option<Cell> {
    (0..grid.columns)
        .flat_map(|c| (0..grid.rows).map(move |r| (c, r)))
        .find(|&cell| is_free(slots, cell, except))
}

/// Case libre la plus proche de `wanted`, dans les limites de la grille.
#[must_use]
pub fn nearest_free(grid: Grid, slots: &[Slot], wanted: Cell, except: Option<usize>) -> Option<Cell> {
    let wanted = (
        wanted.0.clamp(0, grid.columns - 1),
        wanted.1.clamp(0, grid.rows - 1),
    );
    (0..grid.columns)
        .flat_map(|c| (0..grid.rows).map(move |r| (c, r)))
        .filter(|&cell| is_free(slots, cell, except))
        .min_by_key(|&(c, r)| (c - wanted.0).pow(2) + (r - wanted.1).pow(2))
}

/// Case où tomberait une icône dont le centre est en (`x`, `y`) dans la zone des icônes.
#[must_use]
pub fn drop_cell(grid: Grid, slots: &[Slot], x: f32, y: f32, index: usize) -> Option<Cell> {
    let wanted = (
        (x / CELL_WIDTH as f32).floor() as i32,
        (y / CELL_HEIGHT as f32).floor() as i32,
    );
    nearest_free(grid, slots, wanted, Some(index))
}

/// Cases enregistrées : « clé colonne ligne », sans virgule (réservée par le format INI des listes).
#[must_use]
pub fn saved_cell(saved: &[String], key: &str) -> Option<Cell> {
    saved.iter().find_map(|entry| {
        let mut parts = entry.split(' ');
        let (k, c, r) = (parts.next()?, parts.next()?, parts.next()?);
        if k != key || parts.next().is_some() {
            return None;
        }
        Some((c.parse().ok()?, r.parse().ok()?))
    })
}

#[must_use]
pub fn serialize(slots: &[Slot]) -> Vec<String> {
    slots
        .iter()
        .filter_map(|s| s.cell.map(|(c, r)| format!("{} {c} {r}", s.key)))
        .collect()
}

/// Relit les cases enregistrées puis range les icônes : celles sans case, hors de la grille ou en
/// double (écran réduit, barre déplacée) vont sur la case libre la plus proche de leur case voulue.
/// Les autres ne bougent pas.
pub fn arrange(grid: Grid, slots: &mut [Slot], saved: &[String]) {
    for slot in slots.iter_mut() {
        if let Some(cell) = saved_cell(saved, &slot.key) {
            slot.cell = Some(cell);
        }
    }
    let mut taken = HashSet::new();
    let mut misplaced = Vec::new();
    for (i, slot) in slots.iter_mut().enumerate() {
        match slot.cell {
            Some(cell) if grid.contains(cell) && taken.insert(cell) => {}
            _ => {
                misplaced.push((i, slot.cell));
                slot.cell = None;
            }
        }
    }
    for (i, wanted) in misplaced {
        let cell = match wanted.or_else(|| saved_cell(saved, &slots[i].key)) {
            Some(w) => nearest_free(grid, slots, w, Some(i)),
            None => first_free(grid, slots, Some(i)),
        };
        slots[i].cell = cell;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot(key: &str, cell: Option<Cell>) -> Slot {
        Slot {
            key: key.into(),
            cell,
        }
    }

    const GRID: Grid = Grid { columns: 3, rows: 2 };

    #[test]
    fn fitting_has_at_least_one_cell() {
        assert_eq!(Grid::fitting(10, 10), Grid { columns: 1, rows: 1 });
        assert_eq!(Grid::fitting(320, 230), Grid { columns: 3, rows: 2 });
    }

    #[test]
    fn unplaced_icons_fill_top_to_bottom_then_left_to_right() {
        let mut slots = [slot("a", None), slot("b", None), slot("c", None)];
        arrange(GRID, &mut slots, &[]);
        let cells: Vec<_> = slots.iter().map(|s| s.cell).collect();
        assert_eq!(cells, [Some((0, 0)), Some((0, 1)), Some((1, 0))]);
    }

    #[test]
    fn saved_cells_are_restored() {
        let mut slots = [slot("a", None), slot("b", None)];
        arrange(GRID, &mut slots, &["b 2 1".into(), "a 1 0".into()]);
        assert_eq!(slots[0].cell, Some((1, 0)));
        assert_eq!(slots[1].cell, Some((2, 1)));
    }

    #[test]
    fn out_of_grid_icon_goes_to_nearest_free_cell() {
        let mut slots = [slot("a", None), slot("b", None)];
        arrange(GRID, &mut slots, &["a 0 0".into(), "b 9 9".into()]);
        assert_eq!(slots[1].cell, Some((2, 1)));
    }

    #[test]
    fn duplicates_are_separated() {
        let mut slots = [slot("a", None), slot("b", None)];
        arrange(GRID, &mut slots, &["a 1 1".into(), "b 1 1".into()]);
        assert_eq!(slots[0].cell, Some((1, 1)));
        assert_ne!(slots[1].cell, Some((1, 1)));
        assert!(slots[1].cell.is_some());
    }

    #[test]
    fn drop_on_occupied_cell_picks_the_nearest_free_one() {
        let slots = [slot("a", Some((0, 0))), slot("b", Some((1, 0)))];
        // Centre de « b » au-dessus de « a » : la case voulue est occupée.
        let cell = drop_cell(GRID, &slots, 50.0, 50.0, 1);
        assert_eq!(cell, Some((0, 1)));
    }

    #[test]
    fn saved_cell_rejects_malformed_entries() {
        let saved = ["a x 1".to_owned(), "a 1".to_owned(), "a 1 2 3".to_owned()];
        assert_eq!(saved_cell(&saved, "a"), None);
    }

    #[test]
    fn serialize_round_trips() {
        let slots = [slot("a", Some((1, 2))), slot("b", None)];
        assert_eq!(serialize(&slots), ["a 1 2"]);
        assert_eq!(saved_cell(&serialize(&slots), "a"), Some((1, 2)));
    }
}
