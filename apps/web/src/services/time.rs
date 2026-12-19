use chrono::{DateTime, Datelike, Utc};

pub fn now() -> DateTime<Utc> {
    DateTime::from_timestamp_millis(js_sys::Date::now() as i64).unwrap_or_default()
}

/// Jour ISO dans le fuseau du visiteur : 1 = lundi, 7 = dimanche.
pub fn today() -> i16 {
    match js_sys::Date::new_0().get_day() {
        0 => 7,
        day => i16::try_from(day).unwrap_or(1),
    }
}

/// « 1er décembre 2026 ».
pub fn date_label(date: DateTime<Utc>) -> String {
    const MONTHS: [&str; 12] = [
        "janvier",
        "février",
        "mars",
        "avril",
        "mai",
        "juin",
        "juillet",
        "août",
        "septembre",
        "octobre",
        "novembre",
        "décembre",
    ];
    let day = match date.day() {
        1 => "1er".to_owned(),
        day => day.to_string(),
    };
    format!("{day} {} {}", MONTHS[date.month0() as usize], date.year())
}
