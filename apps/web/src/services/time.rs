use crate::i18n::{Lang, lang, t};
use chrono::{DateTime, Datelike, NaiveDate, NaiveDateTime, Utc};
use distrup_shared::weekday_label;
use leptos::{leptos_dom::helpers::set_interval_with_handle, prelude::*};
use std::time::Duration;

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

/// L'heure qu'il est, tenue à jour tant que le composant est affiché : une page
/// laissée ouverte la nuit ne dit plus « Demain » le lendemain.
pub fn clock() -> ReadSignal<NaiveDateTime> {
    let (now, set_now) = signal(local_now());
    let tick = move || {
        let _ = set_now.try_set(local_now());
    };
    if let Ok(handle) = set_interval_with_handle(tick, Duration::from_secs(30)) {
        on_cleanup(move || handle.clear());
    }
    now
}

/// « Aujourd'hui », « Demain » ou « Jeudi 24 décembre ».
pub fn day_label(date: NaiveDate) -> String {
    match (date - local_now().date()).num_days() {
        0 => t("Aujourd'hui").to_owned(),
        1 => t("Demain").to_owned(),
        _ => {
            let weekday = t(weekday_label(date.weekday().number_from_monday() as i16));
            let month = t(MONTHS[date.month0() as usize]);
            let day = date.day();
            match lang() {
                Lang::Es => format!("{weekday} {day} de {month}"),
                Lang::Zh => format!("{month}{day}日 {weekday}"),
                _ => format!("{weekday} {day} {month}"),
            }
        }
    }
}

/// La même date au milieu d'une phrase. L'anglais garde ses majuscules aux
/// jours de la semaine.
pub fn day_label_inline(date: NaiveDate) -> String {
    let label = day_label(date);
    let named = (date - local_now().date()).num_days() > 1;
    if named && lang() == Lang::En {
        label
    } else {
        label.to_lowercase()
    }
}

/// Jour ISO dans le fuseau du visiteur : 1 = lundi, 7 = dimanche.
pub fn today() -> i16 {
    match js_sys::Date::new_0().get_day() {
        0 => 7,
        day => i16::try_from(day).unwrap_or(1),
    }
}

/// « 20 décembre 2026, 17h34 », dans le fuseau du visiteur.
pub fn moment_label(date: DateTime<Utc>) -> String {
    let local = js_sys::Date::new(&(date.timestamp_millis() as f64).into());
    let day = NaiveDate::from_ymd_opt(
        local.get_full_year() as i32,
        local.get_month() + 1,
        local.get_date(),
    );
    let day = day
        .and_then(|day| day.and_hms_opt(0, 0, 0))
        .unwrap_or_default();
    let (hour, minute) = (local.get_hours(), local.get_minutes());
    format!("{}, {hour}h{minute:02}", date_label(day.and_utc()))
}

/// « 1er décembre 2026 ».
pub fn date_label(date: DateTime<Utc>) -> String {
    let (day, month, year) = (date.day(), t(MONTHS[date.month0() as usize]), date.year());
    match lang() {
        Lang::Fr if day == 1 => format!("1er {month} {year}"),
        Lang::Es => format!("{day} de {month} de {year}"),
        Lang::Zh => format!("{year}年{month}{day}日"),
        _ => format!("{day} {month} {year}"),
    }
}
