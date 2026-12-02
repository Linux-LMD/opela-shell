//! Réglages du bureau, écrits par l'application Paramètres dans `<config>/opela/desktop.ini`
//! (format INI de `QSettings`, partagé avec le compositeur). Un fichier absent ou une valeur
//! invalide donne la valeur par défaut : le shell ne doit jamais échouer à cause de ce fichier.

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

pub const MAX_CORNER_RADIUS: i32 = 20;

/// Bord de l'écran où se place la barre des tâches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PanelEdge {
    #[default]
    Bottom,
    Left,
    Right,
    Top,
}

impl PanelEdge {
    #[must_use]
    pub fn is_vertical(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }

    fn parse(value: &str) -> Self {
        match value {
            "top" => Self::Top,
            "left" => Self::Left,
            "right" => Self::Right,
            _ => Self::Bottom,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeMode {
    #[default]
    Light,
    Dark,
    Auto,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesktopSettings {
    pub wallpaper: String,
    pub clock_seconds: bool,
    pub theme: ThemeMode,
    pub accent: String,
    /// Vrai : le lanceur est au début de la barre, faux : au centre.
    pub taskbar_left: bool,
    pub floating_panel: bool,
    pub panel_edge: PanelEdge,
    /// Entrées « clé colonne ligne », une par icône du bureau.
    pub icon_positions: Vec<String>,
    pub corner_radius: i32,
}

impl Default for DesktopSettings {
    fn default() -> Self {
        Self {
            wallpaper: String::new(),
            clock_seconds: false,
            theme: ThemeMode::Light,
            accent: "blue".to_owned(),
            taskbar_left: false,
            floating_panel: true,
            panel_edge: PanelEdge::Bottom,
            icon_positions: Vec::new(),
            corner_radius: 12,
        }
    }
}

impl DesktopSettings {
    /// Lit le fichier ; toute erreur d'entrée-sortie donne les réglages par défaut.
    #[must_use]
    pub fn load(path: &Path) -> Self {
        fs::read_to_string(path)
            .map(|t| Self::parse(&t))
            .unwrap_or_default()
    }

    #[must_use]
    pub fn parse(text: &str) -> Self {
        let values = parse_ini(text);
        let mut s = Self::default();
        let get = |key: &str| values.get(key).map(String::as_str);

        if let Some(v) = get("desktop/wallpaper") {
            s.wallpaper = v.to_owned();
        }
        s.clock_seconds = get("panel/clockSeconds")
            .and_then(parse_bool)
            .unwrap_or(s.clock_seconds);
        s.theme = match get("appearance/theme") {
            Some("dark") => ThemeMode::Dark,
            Some("auto") => ThemeMode::Auto,
            _ => ThemeMode::Light,
        };
        if let Some(v) = get("appearance/accent").filter(|v| !v.is_empty()) {
            s.accent = v.to_owned();
        }
        s.taskbar_left = get("panel/alignment") == Some("left");
        s.floating_panel = get("panel/floating")
            .and_then(parse_bool)
            .unwrap_or(s.floating_panel);
        s.panel_edge = get("panel/edge").map(PanelEdge::parse).unwrap_or_default();
        if let Some(v) = get("desktop/iconPositions") {
            s.icon_positions = split_list(v);
        }
        if let Some(v) = get("appearance/cornerRadius").and_then(|v| v.parse::<i32>().ok()) {
            s.corner_radius = v.clamp(0, MAX_CORNER_RADIUS);
        }
        s
    }
}

/// `<config>/opela` : `$XDG_CONFIG_HOME` s'il est absolu, sinon `~/.config`.
#[must_use]
pub fn settings_directory() -> PathBuf {
    match std::env::var_os("XDG_CONFIG_HOME") {
        Some(c) if Path::new(&c).is_absolute() => PathBuf::from(c).join("opela"),
        _ => PathBuf::from(std::env::var_os("HOME").unwrap_or_else(|| "/".into()))
            .join(".config")
            .join("opela"),
    }
}

#[must_use]
pub fn settings_file() -> PathBuf {
    settings_directory().join("desktop.ini")
}

/// Remplace (ou ajoute) `key` dans `section` d'un texte INI, sans toucher au reste : les autres
/// réglages appartiennent à l'application Paramètres et au compositeur.
#[must_use]
pub fn set_ini_value(text: &str, section: &str, key: &str, value: &str) -> String {
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let header = format!("[{section}]");
    let new_line = format!("{key}={value}");

    let Some(start) = lines.iter().position(|l| l.trim() == header) else {
        if lines.last().is_some_and(|l| !l.trim().is_empty()) {
            lines.push(String::new());
        }
        lines.push(header);
        lines.push(new_line);
        return lines.join("\n") + "\n";
    };
    let end = lines[start + 1..]
        .iter()
        .position(|l| l.trim().starts_with('['))
        .map_or(lines.len(), |i| start + 1 + i);
    let existing = (start + 1..end).find(|&i| lines[i].split_once('=').is_some_and(|(k, _)| k.trim() == key));
    match existing {
        Some(i) => lines[i] = new_line,
        None => {
            // Avant les lignes vides qui séparent la section de la suivante.
            let mut at = end;
            while at > start + 1 && lines[at - 1].trim().is_empty() {
                at -= 1;
            }
            lines.insert(at, new_line);
        }
    }
    lines.join("\n") + "\n"
}

/// Enregistre les cases des icônes (`desktop/iconPositions`), par remplacement atomique du fichier.
///
/// # Errors
/// Si le fichier ne peut pas être lu (autrement que parce qu'il est absent) ou écrit.
pub fn save_icon_positions(path: &Path, positions: &[String]) -> std::io::Result<()> {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    let updated = set_ini_value(&text, "desktop", "iconPositions", &positions.join(", "));
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let temporary = path.with_extension("ini.tmp");
    fs::write(&temporary, updated)?;
    fs::rename(&temporary, path)
}

fn parse_bool(value: &str) -> Option<bool> {
    match value {
        "true" | "1" => Some(true),
        "false" | "0" => Some(false),
        _ => None,
    }
}

fn unquote(value: &str) -> &str {
    value
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .unwrap_or(value)
}

/// Les listes de `QSettings` sont séparées par des virgules ; un élément seul est une simple chaîne.
fn split_list(value: &str) -> Vec<String> {
    unquote(value)
        .split(',')
        .map(|item| unquote(item.trim()).to_owned())
        .filter(|item| !item.is_empty())
        .collect()
}

/// Clés au format « section/clé » ; les clés sans section sont dans « General ».
fn parse_ini(text: &str) -> HashMap<String, String> {
    let mut values = HashMap::new();
    let mut section = String::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = if name == "General" {
                String::new()
            } else {
                name.to_owned()
            };
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let full = if section.is_empty() {
            key.to_owned()
        } else {
            format!("{section}/{key}")
        };
        values.insert(full, value.trim().to_owned());
    }
    values
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_file_gives_defaults() {
        assert_eq!(DesktopSettings::parse(""), DesktopSettings::default());
    }

    #[test]
    fn reads_panel_and_appearance() {
        let s = DesktopSettings::parse(
            "[panel]\nedge=left\nalignment=left\nfloating=false\nclockSeconds=true\n\
             [appearance]\ntheme=auto\naccent=pink\ncornerRadius=99\n",
        );
        assert_eq!(s.panel_edge, PanelEdge::Left);
        assert!(s.taskbar_left && !s.floating_panel && s.clock_seconds);
        assert_eq!(s.theme, ThemeMode::Auto);
        assert_eq!(s.accent, "pink");
        assert_eq!(s.corner_radius, MAX_CORNER_RADIUS);
    }

    #[test]
    fn unknown_edge_falls_back_to_bottom() {
        assert_eq!(
            DesktopSettings::parse("[panel]\nedge=diagonal\n").panel_edge,
            PanelEdge::Bottom
        );
    }

    #[test]
    fn icon_positions_list_and_single_value() {
        let many = DesktopSettings::parse("[desktop]\niconPositions=home 0 0, trash 1 2\n");
        assert_eq!(many.icon_positions, ["home 0 0", "trash 1 2"]);
        let one = DesktopSettings::parse("[desktop]\niconPositions=\"home 3 4\"\n");
        assert_eq!(one.icon_positions, ["home 3 4"]);
    }

    #[test]
    fn set_ini_value_replaces_in_place() {
        let text =
            "[panel]\nedge=top\n\n[desktop]\nwallpaper=ocean\niconPositions=a 0 0\n\n[keyboard]\nlayout=fr\n";
        let out = set_ini_value(text, "desktop", "iconPositions", "a 1 1, b 2 2");
        assert_eq!(
            out,
            "[panel]\nedge=top\n\n[desktop]\nwallpaper=ocean\niconPositions=a 1 1, b 2 2\n\n[keyboard]\nlayout=fr\n"
        );
    }

    #[test]
    fn set_ini_value_appends_to_the_section_or_the_file() {
        let in_section = set_ini_value(
            "[desktop]\nwallpaper=ocean\n\n[panel]\nedge=top\n",
            "desktop",
            "iconPositions",
            "a 0 0",
        );
        assert_eq!(
            in_section,
            "[desktop]\nwallpaper=ocean\niconPositions=a 0 0\n\n[panel]\nedge=top\n"
        );
        let new_section = set_ini_value("[panel]\nedge=top\n", "desktop", "iconPositions", "a 0 0");
        assert_eq!(
            new_section,
            "[panel]\nedge=top\n\n[desktop]\niconPositions=a 0 0\n"
        );
        assert_eq!(set_ini_value("", "desktop", "k", "v"), "[desktop]\nk=v\n");
    }

    #[test]
    fn saved_positions_are_read_back() {
        let text = set_ini_value(
            "",
            "desktop",
            "iconPositions",
            &["a 0 1".to_owned(), "b 2 3".to_owned()].join(", "),
        );
        assert_eq!(DesktopSettings::parse(&text).icon_positions, ["a 0 1", "b 2 3"]);
    }

    #[test]
    fn invalid_values_keep_defaults() {
        let s = DesktopSettings::parse("[panel]\nfloating=maybe\n[appearance]\ncornerRadius=abc\n");
        assert!(s.floating_panel);
        assert_eq!(s.corner_radius, 12);
    }
}
