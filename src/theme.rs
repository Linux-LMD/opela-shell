//! Valeurs de thème d'Opela (miroir de `libs/opela/style/qml/Theme.qml`) : accents et fonds d'écran.
//! Les couleurs sont en ARGB 32 bits, prêtes pour `slint::Color::from_argb_encoded`.

use crate::settings::{DesktopSettings, ThemeMode};

pub const PANEL_HEIGHT: i32 = 48;
/// Marge de la barre flottante, de chaque côté.
pub const FLOATING_GAP: i32 = 8;

struct Accent {
    key: &'static str,
    on_light: u32,
    on_dark: u32,
}

const ACCENTS: [Accent; 6] = [
    Accent {
        key: "blue",
        on_light: 0xFF2563D9,
        on_dark: 0xFF7C9CFF,
    },
    Accent {
        key: "green",
        on_light: 0xFF0E8A6A,
        on_dark: 0xFF5AD1A6,
    },
    Accent {
        key: "orange",
        on_light: 0xFFD2451E,
        on_dark: 0xFFF5935B,
    },
    Accent {
        key: "purple",
        on_light: 0xFF7A3FC4,
        on_dark: 0xFFB794F4,
    },
    Accent {
        key: "pink",
        on_light: 0xFFB5246B,
        on_dark: 0xFFEF7FB4,
    },
    Accent {
        key: "graphite",
        on_light: 0xFF5B6270,
        on_dark: 0xFFAAB1C4,
    },
];

struct Wallpaper {
    key: &'static str,
    top: u32,
    bottom: u32,
}

const WALLPAPERS: [Wallpaper; 4] = [
    Wallpaper {
        key: "nuit",
        top: 0xFF1B1F3B,
        bottom: 0xFF0D1117,
    },
    Wallpaper {
        key: "ocean",
        top: 0xFF0F4C75,
        bottom: 0xFF0A1A2F,
    },
    Wallpaper {
        key: "foret",
        top: 0xFF1E4D3A,
        bottom: 0xFF0B1A14,
    },
    Wallpaper {
        key: "aurore",
        top: 0xFF5B2A6E,
        bottom: 0xFF1A1030,
    },
];

/// Thème « auto » : clair de `DAY_START` à `DAY_END` (heure locale).
const DAY_START: u32 = 7;
const DAY_END: u32 = 19;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    pub dark: bool,
    /// Accent sur la surface du thème.
    pub accent: u32,
    /// Accent sur le fond d'écran, toujours foncé.
    pub wallpaper_accent: u32,
    pub wallpaper_top: u32,
    pub wallpaper_bottom: u32,
}

#[must_use]
pub fn is_dark(mode: ThemeMode, local_hour: u32) -> bool {
    match mode {
        ThemeMode::Dark => true,
        ThemeMode::Light => false,
        ThemeMode::Auto => !(DAY_START..DAY_END).contains(&local_hour),
    }
}

/// Accent choisi, ou le premier si la clé est inconnue.
fn accent(key: &str) -> &'static Accent {
    ACCENTS.iter().find(|a| a.key == key).unwrap_or(&ACCENTS[0])
}

/// Fond choisi, ou le fond par défaut si la clé est inconnue.
fn wallpaper(key: &str) -> &'static Wallpaper {
    WALLPAPERS.iter().find(|w| w.key == key).unwrap_or(&WALLPAPERS[0])
}

#[must_use]
pub fn palette(settings: &DesktopSettings, local_hour: u32) -> Palette {
    let dark = is_dark(settings.theme, local_hour);
    let accent = accent(&settings.accent);
    let wallpaper = wallpaper(&settings.wallpaper);
    Palette {
        dark,
        accent: if dark { accent.on_dark } else { accent.on_light },
        wallpaper_accent: accent.on_dark,
        wallpaper_top: wallpaper.top,
        wallpaper_bottom: wallpaper.bottom,
    }
}

/// Épaisseur de la fenêtre de la barre : sa hauteur, plus la marge si elle flotte.
#[must_use]
pub fn panel_thickness(floating: bool) -> i32 {
    PANEL_HEIGHT + 2 * if floating { FLOATING_GAP } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_theme_follows_the_hour() {
        assert!(is_dark(ThemeMode::Auto, 3));
        assert!(!is_dark(ThemeMode::Auto, 7));
        assert!(!is_dark(ThemeMode::Auto, 18));
        assert!(is_dark(ThemeMode::Auto, 19));
    }

    #[test]
    fn unknown_keys_use_defaults() {
        let settings = DesktopSettings {
            accent: "nope".into(),
            wallpaper: "nope".into(),
            ..Default::default()
        };
        let p = palette(&settings, 12);
        assert_eq!(p.accent, 0xFF2563D9);
        assert_eq!(p.wallpaper_top, 0xFF1B1F3B);
    }

    #[test]
    fn floating_panel_adds_gaps() {
        assert_eq!(panel_thickness(false), 48);
        assert_eq!(panel_thickness(true), 64);
    }
}
