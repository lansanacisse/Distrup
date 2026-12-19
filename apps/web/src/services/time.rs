use chrono::{DateTime, Datelike, NaiveDate, NaiveDateTime, Utc};
use distrup_shared::weekday_label;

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

pub fn now() -> DateTime<Utc> {
    DateTime::from_timestamp_millis(js_sys::Date::now() as i64).unwrap_or_default()
}

/// Date et heure dans le fuseau du visiteur.
pub fn local_now() -> NaiveDateTime {
    let date = js_sys::Date::new_0();
    NaiveDate::from_ymd_opt(
        date.get_full_year() as i32,
        date.get_month() + 1,
        date.get_date(),
    )
    .and_then(|day| day.and_hms_opt(date.get_hours(), date.get_minutes(), 0))
    .unwrap_or_default()
}

/// « Aujourd'hui », « Demain » ou « Jeudi 24 décembre ».
pub fn day_label(date: NaiveDate) -> String {
    match (date - local_now().date()).num_days() {
        0 => "Aujourd'hui".to_owned(),
        1 => "Demain".to_owned(),
        _ => format!(
            "{} {} {}",
            weekday_label(date.weekday().number_from_monday() as i16),
            date.day(),
            MONTHS[date.month0() as usize]
        ),
    }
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
    let day = match date.day() {
        1 => "1er".to_owned(),
        day => day.to_string(),
    };
    format!("{day} {} {}", MONTHS[date.month0() as usize], date.year())
}
