//! Texte de l'horloge de la barre : « mar. 2 déc.  14:05 », ou sur deux lignes sur un bord vertical.
//! La langue des jours et des mois suit la locale (français ou, à défaut, anglais comme la locale « C »).

use chrono::{Datelike, Local, Timelike};

const WEEKDAYS_FR: [&str; 7] = ["lun.", "mar.", "mer.", "jeu.", "ven.", "sam.", "dim."];
const MONTHS_FR: [&str; 12] = [
    "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc.",
];
const WEEKDAYS_EN: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const MONTHS_EN: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Language {
    French,
    #[default]
    English,
}

impl Language {
    /// Langue d'un nom de locale (« fr_FR.UTF-8 », « fr », « C »...) ; tout ce qui n'est pas français
    /// donne l'anglais.
    #[must_use]
    pub fn from_locale(locale: &str) -> Self {
        let language = locale.split(['_', '.', '@']).next().unwrap_or_default();
        if language.eq_ignore_ascii_case("fr") {
            Self::French
        } else {
            Self::English
        }
    }

    /// Première variable définie et non vide parmi `LC_ALL`, `LC_TIME` et `LANG`, dans cet ordre.
    #[must_use]
    pub fn from_env() -> Self {
        ["LC_ALL", "LC_TIME", "LANG"]
            .iter()
            .find_map(|name| std::env::var(name).ok().filter(|v| !v.is_empty()))
            .map(|locale| Self::from_locale(&locale))
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Moment {
    /// 0 : lundi.
    pub weekday: usize,
    pub day: u32,
    /// 0 : janvier.
    pub month: usize,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

impl Moment {
    #[must_use]
    pub fn now() -> Self {
        let now = Local::now();
        Self {
            weekday: now.weekday().num_days_from_monday() as usize,
            day: now.day(),
            month: now.month0() as usize,
            hour: now.hour(),
            minute: now.minute(),
            second: now.second(),
        }
    }
}

/// `compact` : barre verticale, jour et heure sur deux lignes, sans le nom du jour ni les secondes.
#[must_use]
pub fn format(moment: Moment, language: Language, seconds: bool, compact: bool) -> String {
    let Moment {
        weekday,
        day,
        month,
        hour,
        minute,
        second,
    } = moment;
    let (weekday, month) = match language {
        Language::French => (WEEKDAYS_FR[weekday % 7], MONTHS_FR[month % 12]),
        Language::English => (WEEKDAYS_EN[weekday % 7], MONTHS_EN[month % 12]),
    };
    if compact {
        format!("{day} {month}\n{hour:02}:{minute:02}")
    } else if seconds {
        format!("{weekday} {day} {month}  {hour:02}:{minute:02}:{second:02}")
    } else {
        format!("{weekday} {day} {month}  {hour:02}:{minute:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOMENT: Moment = Moment {
        weekday: 1,
        day: 2,
        month: 11,
        hour: 9,
        minute: 5,
        second: 7,
    };

    use Language::{English, French};

    #[test]
    fn horizontal_bar() {
        assert_eq!(format(MOMENT, French, false, false), "mar. 2 déc.  09:05");
        assert_eq!(format(MOMENT, French, true, false), "mar. 2 déc.  09:05:07");
    }

    #[test]
    fn vertical_bar_is_compact_and_has_no_seconds() {
        assert_eq!(format(MOMENT, French, true, true), "2 déc.\n09:05");
    }

    #[test]
    fn english_names() {
        assert_eq!(format(MOMENT, English, false, false), "Tue 2 Dec  09:05");
        assert_eq!(format(MOMENT, English, false, true), "2 Dec\n09:05");
    }

    #[test]
    fn language_follows_the_locale_name() {
        assert_eq!(Language::from_locale("fr_FR.UTF-8"), French);
        assert_eq!(Language::from_locale("fr"), French);
        assert_eq!(Language::from_locale("fr_CA@euro"), French);
        assert_eq!(Language::from_locale("en_US.UTF-8"), English);
        assert_eq!(Language::from_locale("C"), English);
        assert_eq!(Language::from_locale("frisian"), English);
        assert_eq!(Language::from_locale(""), English);
    }
}
