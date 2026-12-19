use crate::{
    components::{Icon, Logo, url},
    services::{favorites::Favorites, is_demo},
};
use leptos::{html::Main, prelude::*};
use leptos_router::{components::Outlet, hooks::use_location};

const LINKS: [(&str, &str); 4] = [
    ("/associations", "Annuaire"),
    ("/villes", "Villes"),
    ("/collectes", "Points de collecte"),
    ("/a-propos", "À propos"),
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
            <main id="contenu" node_ref=main tabindex="-1" class="flex-1 outline-none">
                <Outlet />
            </main>
            <Footer />
        </div>
    }
}

#[component]
fn DemoBanner() -> impl IntoView {
    view! {
        <p class="bg-sun-soft px-4 py-2 text-center text-sm text-sun-ink">
            <strong>"Démonstration : "</strong>
            "ces associations sont fictives, ne vous déplacez pas. Besoin d'aide aujourd'hui ? Contactez le service social de votre Crous."
        </p>
    }
}

#[component]
fn Header() -> impl IntoView {
    let open = RwSignal::new(false);
    let pathname = use_location().pathname;
    Effect::new(move || {
        pathname.track();
        open.set(false);
    });
    let favorites = Favorites::expect();
    let current = move |path: &'static str| {
        pathname.with(|now| now.starts_with(&url(path)).then_some("page"))
    };

    view! {
        <header class="border-b border-line bg-cream">
            <div class="wrap flex flex-wrap items-center justify-between gap-x-6 py-3">
                <a href=url("/") aria-label="Distrup, accueil" class="rounded-lg">
                    <Logo />
                </a>
                <button
                    type="button"
                    class="grid size-11 place-items-center rounded-lg md:hidden"
                    aria-expanded=move || open.get().to_string()
                    aria-controls="menu"
                    aria-label="Menu"
                    on:click=move |_| open.update(|open| *open = !*open)
                >
                    {move || {
                        let name = if open.get() { "close" } else { "menu" };
                        view! { <Icon name class="size-6" /> }
                    }}
                </button>
                <nav
                    id="menu"
                    aria-label="Navigation principale"
                    class="w-full flex-col gap-1 pt-3 pb-2 md:flex md:w-auto md:flex-row md:items-center md:p-0"
                    class:flex=move || open.get()
                    class:hidden=move || !open.get()
                >
                    {LINKS
                        .map(|(path, label)| {
                            view! {
                                <a
                                    href=url(path)
                                    aria-current=move || current(path)
                                    class="rounded-lg px-3 py-2.5 font-medium hover:bg-sand aria-[current]:text-leaf aria-[current]:underline aria-[current]:decoration-2 aria-[current]:underline-offset-8"
                                >
                                    {label}
                                </a>
                            }
                        })
                        .collect_view()}
                    <a
                        href=url("/favoris")
                        aria-current=move || current("/favoris")
                        class="flex items-center gap-2 rounded-lg px-3 py-2.5 font-medium hover:bg-sand aria-[current]:text-leaf"
                    >
                        <Icon name="heart" class="size-5 text-clay" />
                        "Favoris"
                        <Show when=move || { favorites.count() > 0 }>
                            <span class="rounded-full bg-clay px-2 text-sm font-semibold text-white">
                                {move || favorites.count()}
                            </span>
                        </Show>
                    </a>
                    <a href=url("/proposer") class="btn-primary mt-2 md:mt-0 md:ml-2">
                        "Proposer une association"
                    </a>
                </nav>
            </div>
        </header>
    }
}

#[component]
fn Footer() -> impl IntoView {
    let column = |title: &'static str, links: Vec<(&'static str, &'static str)>| {
        view! {
            <div>
                <h2 class="font-sans text-base font-semibold text-white">{title}</h2>
                <ul class="mt-3 space-y-2">
                    {links
                        .into_iter()
                        .map(|(path, label)| {
                            view! {
                                <li>
                                    <a class="text-white/80 hover:text-white hover:underline" href=url(path)>
                                        {label}
                                    </a>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </div>
        }
    };
    view! {
        <footer class="mt-20 bg-leaf-dark text-white/80">
            <div class="wrap grid gap-10 py-12 sm:grid-cols-2 lg:grid-cols-[2fr_1fr_1fr_1fr]">
                <div>
                    <Logo inverted=true />
                    <p class="mt-4 max-w-sm">
                        "L'aide alimentaire étudiante, accessible en un instant. Distrup ne remplace pas les associations : il les rend visibles."
                    </p>
                </div>
                {column(
                    "Trouver",
                    vec![
                        ("/associations", "Annuaire"),
                        ("/villes", "Villes"),
                        ("/favoris", "Favoris"),
                    ],
                )}
                {column(
                    "Contribuer",
                    vec![
                        ("/proposer", "Proposer une association"),
                        ("/signaler", "Signaler une erreur"),
                        ("/collectes", "Donner des denrées"),
                    ],
                )}
                {column(
                    "Distrup",
                    vec![
                        ("/a-propos", "À propos"),
                        ("/aide", "Aide"),
                        ("/confidentialite", "Confidentialité"),
                        ("/admin", "Administration"),
                    ],
                )}
            </div>
        </footer>
    }
}
