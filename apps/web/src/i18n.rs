//! Langue de l'interface. Les textes sont écrits en français dans le code ; un
//! fichier de `locales/` donne leur traduction. L'administration reste en
//! français.

use crate::{
    components::base_path,
    services::{is_static, local},
};
use leptos::prelude::{document, window};
use std::{collections::HashMap, sync::LazyLock};

const KEY: &str = "distrup.lang";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Fr,
    En,
    Es,
    Ar,
    Zh,
    It,
}

impl Lang {
    /// Français, anglais, espagnol, puis les langues des premiers pays d'origine
    /// des étudiants étrangers (Campus France) : Maroc, Algérie, Chine, Italie.
    pub const ALL: [Self; 6] = [Self::Fr, Self::En, Self::Es, Self::Ar, Self::Zh, Self::It];

    pub const fn code(self) -> &'static str {
        match self {
            Self::Fr => "fr",
            Self::En => "en",
            Self::Es => "es",
            Self::Ar => "ar",
            Self::Zh => "zh",
            Self::It => "it",
        }
    }

    /// Nom de la langue, écrit dans cette langue.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Fr => "Français",
            Self::En => "English",
            Self::Es => "Español",
            Self::Ar => "العربية",
            Self::Zh => "中文",
            Self::It => "Italiano",
        }
    }

    /// Sens de lecture.
    const fn direction(self) -> &'static str {
        match self {
            Self::Ar => "rtl",
            _ => "ltr",
        }
    }

    const fn dictionary(self) -> &'static str {
        match self {
            Self::Fr => "{}",
            Self::En => include_str!("../locales/en.json"),
            Self::Es => include_str!("../locales/es.json"),
            Self::Ar => include_str!("../locales/ar.json"),
            Self::Zh => include_str!("../locales/zh.json"),
            Self::It => include_str!("../locales/it.json"),
        }
    }
}

/// Langue choisie. Fixe pendant la visite : en changer recharge la page.
fn chosen() -> Lang {
    static LANG: LazyLock<Lang> = LazyLock::new(|| {
        let code: Option<String> = local::read(KEY);
        Lang::ALL
            .into_iter()
            .find(|lang| code.as_deref() == Some(lang.code()))
            .unwrap_or(Lang::Fr)
    });
    *LANG
}

/// Langue de la page affichée.
pub fn lang() -> Lang {
    let in_admin = || {
        window().location().pathname().is_ok_and(|path| {
            path.strip_prefix(base_path())
                .unwrap_or(&path)
                .starts_with("/admin")
        })
    };
    match chosen() {
        Lang::Fr => Lang::Fr,
        _ if in_admin() => Lang::Fr,
        other => other,
    }
}

pub fn change(lang: Lang) {
    local::write(KEY, &lang.code());
    let _ = window().location().reload();
}

/// Annonce la langue de la page au navigateur et aux lecteurs d'écran.
pub fn mark_document() {
    if let Some(root) = document().document_element() {
        let _ = root.set_attribute("lang", lang().code());
        let _ = root.set_attribute("dir", lang().direction());
    }
}

fn find(text: &str) -> Option<&'static str> {
    static WORDS: LazyLock<HashMap<String, String>> =
        LazyLock::new(|| serde_json::from_str(chosen().dictionary()).unwrap_or_default());
    let found = WORDS.get(text).map(String::as_str);
    // Repéré par les tests de bout en bout.
    if found.is_none() && is_static() {
        leptos::logging::warn!("traduction absente : {text}");
    }
    found
}

/// Traduit un texte de l'interface.
pub fn t(text: &'static str) -> &'static str {
    match lang() {
        Lang::Fr => text,
        _ => find(text).unwrap_or(text),
    }
}

/// Traduit un texte venu des données, sinon le laisse en français.
pub fn data(text: &str) -> String {
    match lang() {
        Lang::Fr => text,
        _ => find(text).unwrap_or(text),
    }
    .to_owned()
}

/// Traduit un modèle, puis remplace chaque « {} » dans l'ordre.
pub fn fill(model: &'static str, values: &[&str]) -> String {
    let mut parts = t(model).split("{}");
    let mut out = parts.next().unwrap_or_default().to_owned();
    for (index, part) in parts.enumerate() {
        out.push_str(values.get(index).copied().unwrap_or_default());
        out.push_str(part);
    }
    out
}
