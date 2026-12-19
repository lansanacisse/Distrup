//! Normalisation de texte : slugs, recherche sans accents, espaces.

/// Remplace une lettre accentuée courante en français par sa forme de base.
fn fold(c: char) -> &'static str {
    match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => "a",
        'ç' => "c",
        'è' | 'é' | 'ê' | 'ë' => "e",
        'ì' | 'í' | 'î' | 'ï' => "i",
        'ñ' => "n",
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' => "o",
        'ù' | 'ú' | 'û' | 'ü' => "u",
        'ý' | 'ÿ' => "y",
        'œ' => "oe",
        'æ' => "ae",
        _ => "",
    }
}

/// Forme utilisée pour chercher et comparer : minuscules, sans accents, mots
/// séparés par une seule espace.
pub fn search_key(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for c in input.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !fold(c).is_empty() {
            out.push_str(fold(c));
        } else if !out.is_empty() && !out.ends_with(' ') {
            out.push(' ');
        }
    }
    out.truncate(out.trim_end().len());
    out
}

/// Identifiant d'URL : `Clermont-Ferrand` devient `clermont-ferrand`.
pub fn slugify(input: &str) -> String {
    search_key(input).replace(' ', "-")
}

pub fn is_slug(input: &str) -> bool {
    !input.is_empty()
        && input.len() <= 120
        && input.split('-').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

/// Supprime les espaces superflus (début, fin, répétitions).
pub fn squish(input: &str) -> String {
    input.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Comme [`squish`], mais renvoie `None` si rien ne reste.
pub fn squish_opt(input: Option<&str>) -> Option<String> {
    input.map(squish).filter(|s| !s.is_empty())
}

/// Vrai si la saisie désigne la ville, par son nom ou par un code postal
/// (éventuellement incomplet, à partir de deux chiffres).
pub fn city_matches(name: &str, postal_codes: &[String], query: &str) -> bool {
    let query = query.trim();
    if query.is_empty() {
        return true;
    }
    let digits: String = query.chars().filter(|c| !c.is_whitespace()).collect();
    if digits.chars().all(|c| c.is_ascii_digit()) {
        return digits.len() >= 2 && postal_codes.iter().any(|code| code.starts_with(&digits));
    }
    search_key(name).contains(&search_key(query))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_key_ignores_case_accents_and_punctuation() {
        assert_eq!(search_key("  Les Bruits du Cœur ! "), "les bruits du coeur");
        assert_eq!(search_key("ÉPICERIE  solidaire"), "epicerie solidaire");
        assert_eq!(search_key("!!!"), "");
    }

    #[test]
    fn slugs() {
        assert_eq!(slugify("Clermont-Ferrand"), "clermont-ferrand");
        assert_eq!(slugify("L'Assiette d'à côté"), "l-assiette-d-a-cote");
        assert!(is_slug("clermont-ferrand"));
        for bad in ["", "-a", "a-", "a--b", "Nancy", "é", "a b", "../x"] {
            assert!(!is_slug(bad), "{bad}");
        }
    }

    #[test]
    fn squish_spaces() {
        assert_eq!(squish("  a \n b  "), "a b");
        assert_eq!(squish_opt(Some("   ")), None);
        assert_eq!(squish_opt(None), None);
    }

    #[test]
    fn city_by_name_or_postal_code() {
        let codes = vec!["54000".to_owned(), "54100".to_owned()];
        assert!(city_matches("Nancy", &codes, "nan"));
        assert!(city_matches("Nancy", &codes, "54 000"));
        assert!(city_matches("Nancy", &codes, "54"));
        assert!(city_matches("Nancy", &codes, ""));
        assert!(!city_matches("Nancy", &codes, "5"));
        assert!(!city_matches("Nancy", &codes, "75001"));
        assert!(!city_matches("Nancy", &codes, "paris"));
    }
}
