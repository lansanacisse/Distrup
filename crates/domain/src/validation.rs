//! Contrôles de format partagés par le navigateur, l'API et l'import.

pub const MAX_URL: usize = 2000;
pub const MAX_EMAIL: usize = 254;

/// Découpe une URL web et renvoie son hôte, ou `None` si elle n'est pas
/// acceptable. Liste blanche volontairement stricte : `http(s)` uniquement,
/// sans identifiants (`user@host`), ce qui écarte `javascript:` et `data:`.
fn web_host(url: &str) -> Option<&str> {
    if url.len() > MAX_URL || url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return None;
    }
    let (scheme, rest) = url.split_once("://")?;
    if !scheme.eq_ignore_ascii_case("https") && !scheme.eq_ignore_ascii_case("http") {
        return None;
    }
    let authority = rest.split(['/', '?', '#', '\\']).next()?;
    if authority.contains('@') {
        return None;
    }
    let host = authority.split(':').next()?;
    is_hostname(host).then_some(host)
}

fn is_hostname(host: &str) -> bool {
    host.len() <= 253
        && host.contains('.')
        && host.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label.chars().all(|c| c.is_alphanumeric() || c == '-')
        })
}

/// URL `http` ou `https` pointant vers un nom de domaine.
pub fn is_web_url(url: &str) -> bool {
    web_host(url).is_some()
}

/// Les images doivent être servies en HTTPS.
pub fn is_secure_image_url(url: &str) -> bool {
    is_web_url(url)
        && url
            .get(..8)
            .is_some_and(|s| s.eq_ignore_ascii_case("https://"))
}

pub fn is_email(email: &str) -> bool {
    let Some((local, host)) = email.rsplit_once('@') else {
        return false;
    };
    email.len() <= MAX_EMAIL
        && !local.is_empty()
        && local.len() <= 64
        && !local.starts_with('.')
        && !local.ends_with('.')
        && local
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "!#$%&'*+/=?^_`{|}~.-".contains(c))
        && is_hostname(host)
}

/// Code postal français : cinq chiffres.
pub fn is_postal_code(code: &str) -> bool {
    code.len() == 5 && code.bytes().all(|b| b.is_ascii_digit())
}

/// Numéro de téléphone lisible : chiffres et séparateurs usuels.
pub fn is_phone(phone: &str) -> bool {
    let digits = phone.chars().filter(char::is_ascii_digit).count();
    (3..=15).contains(&digits)
        && phone.len() <= 30
        && phone
            .chars()
            .all(|c| c.is_ascii_digit() || " .-()+".contains(c))
}

pub fn is_latitude(value: f64) -> bool {
    (-90.0..=90.0).contains(&value)
}

pub fn is_longitude(value: f64) -> bool {
    (-180.0..=180.0).contains(&value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn web_urls() {
        for ok in [
            "https://example.org",
            "http://example.org/a?b=c#d",
            "HTTPS://Example.org:8443/x",
            "https://épicerie.example.org",
        ] {
            assert!(is_web_url(ok), "{ok}");
        }
        for bad in [
            "",
            "example.org",
            "javascript:alert(1)",
            "javascript://example.org/%0aalert(1)",
            "data:text/html,x",
            "ftp://example.org",
            "https://",
            "https://localhost",
            "https://user:pass@example.org",
            "https://exa mple.org",
            "https://-a.org",
        ] {
            assert!(!is_web_url(bad), "{bad}");
        }
        assert!(!is_web_url(&format!(
            "https://example.org/{}",
            "a".repeat(MAX_URL)
        )));
    }

    #[test]
    fn images_require_https() {
        assert!(is_secure_image_url("https://example.org/logo.png"));
        assert!(!is_secure_image_url("http://example.org/logo.png"));
    }

    #[test]
    fn emails() {
        assert!(is_email("contact@example.org"));
        assert!(is_email("prenom.nom+asso@mail.example.org"));
        for bad in [
            "",
            "a",
            "a@b",
            "@example.org",
            "a b@example.org",
            ".a@example.org",
            "a@exa_mple.org",
        ] {
            assert!(!is_email(bad), "{bad}");
        }
    }

    #[test]
    fn postal_codes_and_phones() {
        assert!(is_postal_code("06000"));
        assert!(!is_postal_code("6000"));
        assert!(!is_postal_code("7500A"));
        assert!(is_phone("03 53 01 00 00"));
        assert!(is_phone("+33 3 53 01 00 00"));
        assert!(!is_phone("appelez-nous"));
        assert!(!is_phone(""));
    }

    #[test]
    fn coordinates() {
        assert!(is_latitude(48.69) && !is_latitude(90.1) && !is_latitude(f64::NAN));
        assert!(is_longitude(6.18) && !is_longitude(-180.5));
    }
}
