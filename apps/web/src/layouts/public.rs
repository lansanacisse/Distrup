use crate::i18n::{self, t};
use crate::{
    components::{Icon, Logo, base_path, url},
    services::{favorites::Favorites, registrations::Registrations},
};
use leptos::{html::Main, prelude::*};
use leptos_router::{components::Outlet, hooks::use_location};

/// Menu du haut, sur ordinateur et tablette.
const LINKS: [(&str, &str); 4] = [
    ("/", "Accueil"),
    ("/associations", "Annuaire"),
    ("/inscriptions", "Mes inscriptions"),
    ("/a-propos", "À propos"),
];

/// Onglets du bas, sur téléphone : adresse, icône, libellé.
const TABS: [(&str, &str, &str); 5] = [
    ("/", "home", "Accueil"),
    ("/associations", "store", "Annuaire"),
    ("/inscriptions", "calendar", "Inscriptions"),
    ("/favoris", "heart", "Favoris"),
    ("/reglages", "settings", "Réglages"),
];

#[component]
pub fn PublicLayout() -> impl IntoView {
    i18n::mark_document();
    let main = NodeRef::<Main>::new();
    let pathname = use_location().pathname;
    // À chaque changement de page, le focus suit : un lecteur d'écran annonce
    // le nouveau contenu au lieu de rester sur l'ancien lien.
    Effect::new(move |previous: Option<String>| {
        let current = pathname.get();
        if previous.is_some_and(|previous| previous != current)
            && let Some(main) = main.get_untracked()
        {
            let _ = main.focus();
        }
        current
    });

    view! {
        <a
            href="#contenu"
            class="sr-only focus:not-sr-only focus:absolute focus:z-50 focus:m-2 focus:rounded-lg focus:bg-paper focus:p-3"
            on:click=move |ev| {
                ev.prevent_default();
                if let Some(main) = main.get_untracked() {
                    let _ = main.focus();
                }
            }
        >
            {t("Aller au contenu")}
        </a>
        <div class="flex min-h-dvh flex-col">
            <Header />
            <main id="contenu" node_ref=main tabindex="-1" class="flex-1 outline-none max-md:pt-[env(safe-area-inset-top)] max-md:pb-32">
                <Outlet />
            </main>
            <Footer />
            <TabBar />
        </div>
    }
}

fn is_home(now: &str) -> bool {
    now.trim_end_matches('/').is_empty()
}

/// Chemin courant, sans le préfixe de publication.
fn is_at(pathname: Memo<String>, test: impl Fn(&str) -> bool) -> Option<&'static str> {
    pathname.with(|now| test(now.strip_prefix(base_path()).unwrap_or(now)).then_some("page"))
}

#[component]
fn Count(#[prop(into)] value: Signal<usize>, class: &'static str) -> impl IntoView {
    view! {
        <Show when=move || { value.get() > 0 }>
            <span class=format!(
                "min-w-5 rounded-full px-1 text-center text-xs leading-5 {class}",
            )>{value}</span>
        </Show>
    }
}

#[component]
fn Header() -> impl IntoView {
    let favorites = Favorites::expect();
    let pathname = use_location().pathname;
    // Ailleurs que sur l'accueil, la page s'ouvre sur son titre.
    let inside = move || is_at(pathname, is_home).is_none();
    view! {
        <header class=("max-md:hidden", inside)>
            <div class="wrap flex items-center justify-between gap-4 pt-6 md:py-4">
                <a href=url("/") aria-label=t("Distrup, accueil") class="rounded-full" class=("hidden", inside)>
                    <Logo />
                </a>
                <nav
                    aria-label=t("Navigation principale")
                    class="ms-auto flex items-center gap-1 max-md:hidden"
                >
                    {LINKS
                        .map(|(path, label)| {
                            view! {
                                <a
                                    href=url(path)
                                    aria-current=move || {
                                        is_at(pathname, |now| if path == "/" { is_home(now) } else { now.starts_with(path) })
                                    }
                                    class=("max-lg:hidden", path == "/a-propos")
                                    class="rounded-full px-3 py-2.5 font-medium whitespace-nowrap hover:bg-mist aria-[current]:bg-mirabelle aria-[current]:text-plum lg:px-4"
                                >
                                    {t(label)}
                                </a>
                            }
                        })
                        .collect_view()}
                    <a
                        href=url("/favoris")
                        aria-current=move || is_at(pathname, |now| now.starts_with("/favoris"))
                        class="flex items-center gap-2 rounded-full px-3 py-2.5 font-medium hover:bg-mist lg:px-4 aria-[current]:bg-mirabelle aria-[current]:text-plum aria-[current]:[&_svg]:fill-current"
                    >
                        <Icon name="heart" />
                        {t("Favoris")}
                        <Count value=Signal::derive(move || favorites.count()) class="bg-plum text-white" />
                    </a>
                </nav>
            </div>
        </header>
    }
}

/// Barre d'onglets du téléphone, comme dans une application.
#[component]
fn TabBar() -> impl IntoView {
    let (favorites, registrations) = (Favorites::expect(), Registrations::expect());
    let pathname = use_location().pathname;
    let current = move |path: &'static str| {
        is_at(pathname, |now| match path {
            "/" => is_home(now),
            "/associations" => now.starts_with(path),
            "/reglages" => [
                path,
                "/configuration",
                "/aide",
                "/signaler",
                "/confidentialite",
                "/mentions-legales",
                "/soutenir",
                "/a-propos",
            ]
            .iter()
            .any(|page| now.starts_with(page)),
            _ => now.starts_with(path),
        })
    };
    view! {
        <nav
            aria-label=t("Onglets")
            class="fixed inset-x-0 bottom-0 z-40 bg-plum pb-[env(safe-area-inset-bottom)] md:hidden"
        >
            <ul class="grid grid-cols-5 p-2">
                {TABS
                    .map(|(path, icon, label)| {
                        view! {
                            <li>
                                <a
                                    href=url(path)
                                    aria-current=move || current(path)
                                    class="relative flex flex-col items-center gap-0.5 rounded-2xl py-1.5 text-xs max-[359px]:text-[0.6875rem] max-[359px]:tracking-tight font-medium text-white/75 transition-colors focus-visible:outline-mirabelle aria-[current]:bg-mirabelle aria-[current]:text-plum aria-[current]:[&_svg]:fill-current"
                                    class=("[&_svg]:fill-none!", matches!(path, "/reglages" | "/inscriptions"))
                                >
                                    <Icon name=icon class="size-6" />
                                    {t(label)}
                                    <Count
                                        value=Signal::derive(move || match path {
                                            "/favoris" => favorites.count(),
                                            "/inscriptions" => registrations.count(),
                                            _ => 0,
                                        })
                                        class="absolute top-0.5 start-1/2 ms-2 bg-white text-plum"
                                    />
                                </a>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </nav>
    }
}

/// Pied de page de l'ordinateur : seulement ce que le menu ne montre pas. Sur
/// téléphone, ces pages sont dans l'onglet Réglages.
#[component]
fn Footer() -> impl IntoView {
    let links = [
        // Absente du menu sur tablette, faute de place.
        ("/a-propos", "À propos"),
        ("/configuration", "Configurer l'application"),
        ("/aide", "Aide"),
        ("/signaler", "Signaler une erreur"),
        ("/confidentialite", "Confidentialité"),
        ("/mentions-legales", "Mentions légales"),
        ("/soutenir", "Soutien et dons"),
        ("/admin", "Administration"),
    ];
    view! {
        <footer class="mt-24 bg-plum text-white max-md:hidden">
            <div class="wrap flex flex-wrap items-center justify-between gap-x-12 gap-y-6 py-12">
                <Logo inverted=true />
                <ul class="flex flex-wrap gap-x-6">
                    {links
                        .map(|(path, label)| {
                            view! {
                                <li class=("lg:hidden", path == "/a-propos")>
                                    <a
                                        class="inline-flex min-h-11 items-center text-white/80 hover:text-white focus-visible:outline-mirabelle"
                                        href=url(path)
                                    >
                                        {t(label)}
                                    </a>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </div>
        </footer>
    }
}
