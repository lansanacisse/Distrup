use super::url;
use distrup_domain::DistributionKind;
use distrup_shared::Association;
use leptos::prelude::*;

/// Logos officiels servis par le site : le visiteur ne contacte aucun tiers.
fn official_logo(slug: &str) -> Option<&'static str> {
    [
        ("cop1-", "cop1.svg"),
        ("secours-populaire-", "secours-populaire.svg"),
        ("restos-du-coeur-", "restos-du-coeur.webp"),
        ("convives-", "convives.webp"),
        ("unis-et-solidaires", "unis-et-solidaires.webp"),
        ("linkee-", "linkee.webp"),
        ("collectif-solidarite-etudiante-", "cse-lyon.webp"),
        ("escale-solidaire-", "escales-solidaires.webp"),
        ("saint-vincent-de-paul-", "saint-vincent-de-paul.svg"),
    ]
    .into_iter()
    .find_map(|(prefix, file)| slug.starts_with(prefix).then_some(file))
}

fn illustration(kind: Option<&DistributionKind>) -> &'static str {
    match kind {
        Some(DistributionKind::Meal) => include_str!("../../stickers/repas.svg"),
        Some(DistributionKind::Grocery) => include_str!("../../stickers/epicerie.svg"),
        Some(DistributionKind::Produce) => include_str!("../../stickers/legumes.svg"),
        Some(DistributionKind::Parcel) | None => include_str!("../../stickers/colis.svg"),
    }
}

/// Logo de l'association, ou dessin de l'aide proposée tant qu'elle n'en a pas.
/// Décoratif : le nom est toujours écrit à côté.
#[component]
pub fn AssociationImage(association: Association, class: &'static str) -> impl IntoView {
    let logo = association.logo_url.clone().or_else(|| {
        official_logo(&association.slug).map(|file| url(&format!("/public/logos/{file}")))
    });
    match logo {
        // Fond blanc constant : les logos restent lisibles en mode sombre.
        Some(src) => view! {
            <img
                src=src
                alt=""
                loading="lazy"
                referrerpolicy="no-referrer"
                data-logo
                class=format!("aspect-square shrink-0 rounded-card bg-white object-contain p-1.5 {class}")
            />
        }
        .into_any(),
        None => view! {
            <div
                class=format!("shrink-0 {class}")
                aria-hidden="true"
                inner_html=illustration(association.kinds().first())
            ></div>
        }
        .into_any(),
    }
}
