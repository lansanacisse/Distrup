use crate::{
    components::{Icon, Logo, base_path, url},
    services::{favorites::Favorites, is_demo, registrations::Registrations},
};
use leptos::{html::Main, prelude::*};
use leptos_router::{components::Outlet, hooks::use_location};

/// Menu du haut, sur ordinateur et tablette.
const LINKS: [(&str, &str); 4] = [
    ("/associations", "Annuaire"),
    ("/villes", "Villes"),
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
            class="sr-only focus:not-sr-only focus:absolute focus:z-50 focus:m-2 focus:rounded-lg focus:bg-white focus:p-3"
            on:click=move |ev| {
                ev.prevent_default();
                if let Some(main) = main.get_untracked() {
                    let _ = main.focus();
                }
            }
        >
            "Aller au contenu"
        </a>
        <div class="flex min-h-dvh flex-col">
            {is_demo().then(|| view! { <DemoBanner /> })} <Header />
            <main id="contenu" node_ref=main tabindex="-1" class="flex-1 outline-none max-md:pb-32">
                <Outlet />
            </main>
            <Footer />
            <TabBar />
        </div>
    }
}

#[component]
fn DemoBanner() -> impl IntoView {
    view! {
        <p class="bg-mist px-4 py-2 text-center text-sm text-plum">
            <strong>"Démonstration : "</strong>
            "associations fictives, ne vous déplacez pas."
            <span class="max-md:hidden">
                " Besoin d'aide aujourd'hui ? Contactez le service social de votre Crous."
            </span>
        </p>
    }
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
    view! {
        <header class="border-b border-line bg-white max-md:sticky max-md:top-0 max-md:z-30">
            <div class="wrap flex items-center justify-between gap-4 py-2 md:py-4">
                <a href=url("/") aria-label="Distrup, accueil" class="rounded-full">
                    <Logo />
                </a>
                <nav
                    aria-label="Navigation principale"
                    class="flex items-center gap-1 max-md:hidden"
                >
                    {LINKS
                        .map(|(path, label)| {
                            view! {
                                <a
                                    href=url(path)
                                    aria-current=move || is_at(pathname, |now| now.starts_with(path))
                                    class=("max-lg:hidden", path == "/a-propos")
                                    class="rounded-full px-3 py-2.5 font-medium whitespace-nowrap hover:bg-mist aria-[current]:underline aria-[current]:decoration-mirabelle aria-[current]:decoration-4 aria-[current]:underline-offset-8 lg:px-4"
                                >
                                    {label}
                                </a>
                            }
                        })
                        .collect_view()}
                    <a
                        href=url("/favoris")
                        aria-current=move || is_at(pathname, |now| now.starts_with("/favoris"))
                        class="flex items-center gap-2 rounded-full px-3 py-2.5 font-medium hover:bg-mist lg:px-4 aria-[current]:[&_svg]:fill-current"
                    >
                        <Icon name="heart" />
                        "Favoris"
                        <Count value=Signal::derive(move || favorites.count()) class="bg-mirabelle" />
                    </a>
                </nav>
                <a href=url("/proposer") class="btn-primary max-md:px-4 max-md:py-2">
                    <span>
                        "Proposer" <span class="max-lg:sr-only">" une association"</span>
                    </span>
                </a>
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
            "/" => now.trim_end_matches('/').is_empty(),
            "/associations" => now.starts_with(path) || now.starts_with("/villes"),
            "/reglages" => [path, "/aide", "/signaler", "/confidentialite", "/a-propos"]
                .iter()
                .any(|page| now.starts_with(page)),
            _ => now.starts_with(path),
        })
    };
    view! {
        <nav
            aria-label="Onglets"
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
                                    {label}
                                    <Count
                                        value=Signal::derive(move || match path {
                                            "/favoris" => favorites.count(),
                                            "/inscriptions" => registrations.count(),
                                            _ => 0,
                                        })
                                        class="absolute top-0.5 left-1/2 ml-2 bg-white text-plum"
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
        ("/reglages", "Réglages"),
        ("/aide", "Aide"),
        ("/signaler", "Signaler une erreur"),
        ("/confidentialite", "Confidentialité"),
        ("/admin", "Administration"),
    ];
    view! {
        <footer class="mt-24 bg-plum text-white max-md:hidden">
            <div class="wrap flex flex-wrap items-end justify-between gap-x-12 gap-y-6 py-12">
                <div>
                    <Logo inverted=true />
                    <p class="mt-4 max-w-sm text-white/80">
                        "Distrup ne remplace pas les associations : il les rend visibles."
                    </p>
                </div>
                <ul class="flex flex-wrap gap-x-6">
                    {links
                        .map(|(path, label)| {
                            view! {
                                <li class=("lg:hidden", path == "/a-propos")>
                                    <a
                                        class="inline-flex min-h-11 items-center text-white/80 hover:text-white hover:underline focus-visible:outline-mirabelle"
                                        href=url(path)
                                    >
                                        {label}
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
