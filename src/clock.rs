//! Texte de l'horloge de la barre : « mar. 2 déc.  14:05 », ou sur deux lignes sur un bord vertical.

use chrono::{Datelike, Local, Timelike};

const WEEKDAYS: [&str; 7] = ["lun.", "mar.", "mer.", "jeu.", "ven.", "sam.", "dim."];
const MONTHS: [&str; 12] = [
    "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc.",
];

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
pub fn format(moment: Moment, seconds: bool, compact: bool) -> String {
    let Moment {
        weekday,
        day,
        month,
        hour,
        minute,
        second,
    } = moment;
    let (weekday, month) = (WEEKDAYS[weekday % 7], MONTHS[month % 12]);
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

    #[test]
    fn horizontal_bar() {
        assert_eq!(format(MOMENT, false, false), "mar. 2 déc.  09:05");
        assert_eq!(format(MOMENT, true, false), "mar. 2 déc.  09:05:07");
    }

    #[test]
    fn vertical_bar_is_compact_and_has_no_seconds() {
        assert_eq!(format(MOMENT, true, true), "2 déc.\n09:05");
    }
}
