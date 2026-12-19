use crate::{
    components::{Errors, FormError, Logo, PageTitle, TextField, set_error, url},
    services::{Reply, admin, is_demo},
};
use distrup_shared::{AdminSession, LoginInput};
use leptos::{prelude::*, task::spawn_local};
use leptos_router::{components::Outlet, hooks::use_location};

const LINKS: [(&str, &str); 6] = [
    ("/admin", "Tableau de bord"),
    ("/admin/associations", "Associations"),
    ("/admin/villes", "Villes"),
    ("/admin/suggestions", "Suggestions"),
    ("/admin/signalements", "Signalements"),
    ("/admin/historique", "Historique"),
];

/// Relance le contrôle de session, par exemple quand elle a expiré.
#[derive(Clone, Copy)]
pub struct Refresh(pub Callback<()>);

#[component]
pub fn AdminLayout() -> impl IntoView {
    let session = LocalResource::new(admin::session);
    provide_context(Refresh(Callback::new(move |()| session.refetch())));
    // Ne recrée pas la page ouverte (et sa saisie) si la session est inchangée.
    let state = Memo::new_with_compare(
        move |_| session.get(),
        |a: Option<&Option<Reply<AdminSession>>>, b| a != b,
    );
    view! {
        <PageTitle text="Administration" />
        {move || match state.get() {
            None => view! { <p role="status" class="p-12 text-center text-muted">"Chargement…"</p> }.into_any(),
            Some(Ok(session)) => view! { <Shell session /> }.into_any(),
            Some(Err(error)) => {
                let message = (error.code != "unauthorized").then_some(error);
                view! { <Login message /> }.into_any()
            }
        }}
    }
}

#[component]
fn Shell(session: AdminSession) -> impl IntoView {
    let pathname = use_location().pathname;
    let Refresh(refresh) = expect_context();
    let logout = move |_| {
        spawn_local(async move {
            let _ = admin::logout().await;
            refresh.run(());
        });
    };
    let current = move |path: &'static str| {
        let target = url(path);
        pathname.with(|now| {
            let now = now.trim_end_matches('/');
            let here = now == target || (path != "/admin" && now.starts_with(&target));
            here.then_some("page")
        })
    };
    view! {
        <div class="min-h-dvh bg-white lg:grid lg:grid-cols-[15rem_1fr]">
            <header class="border-line bg-mist max-lg:border-b lg:min-h-dvh lg:border-r">
                <div class="flex items-center justify-between gap-4 p-4 lg:block">
                    <a href=url("/admin") aria-label="Administration de Distrup">
                        <Logo />
                    </a>
                    <p class="text-sm lg:mt-3">
                        <a class="link" href=url("/")>
                            "Voir le site"
                        </a>
                    </p>
                </div>
                <nav
                    aria-label="Administration"
                    class="flex gap-1 overflow-x-auto px-2 pb-2 lg:flex-col"
                >
                    {LINKS
                        .map(|(path, label)| {
                            view! {
                                <a
                                    href=url(path)
                                    aria-current=move || current(path)
                                    class="rounded-lg px-3 py-2.5 font-medium whitespace-nowrap hover:bg-white aria-[current]:bg-plum aria-[current]:text-white"
                                >
                                    {label}
                                </a>
                            }
                        })
                        .collect_view()}
                </nav>
            </header>
            <div class="min-w-0">
                {if is_demo() {
                    view! {
                        <p class="bg-mirabelle px-4 py-3 text-plum sm:px-8">
                            <strong>"Aperçu sans connexion. "</strong>
                            "Copie de l'annuaire : vos changements ne touchent pas le site public et disparaissent au rechargement. La vraie administration exige l'API et un compte."
                        </p>
                    }
                        .into_any()
                } else {
                    view! {
                        <p class="flex flex-wrap items-center justify-end gap-x-4 border-b border-line px-4 py-2 text-sm text-muted sm:px-8">
                            <span>{session.email} ", " {session.role.label()}</span>
                            <button type="button" class="link min-h-11" on:click=logout>
                                "Se déconnecter"
                            </button>
                        </p>
                    }
                        .into_any()
                }} <main class="max-w-5xl px-4 py-8 sm:px-8">
                    <Outlet />
                </main>
            </div>
        </div>
    }
}

#[component]
fn Login(message: Option<distrup_shared::ApiError>) -> impl IntoView {
    let Refresh(refresh) = expect_context();
    let (email, password) = (RwSignal::new(String::new()), RwSignal::new(String::new()));
    let errors: Errors = RwSignal::default();
    let sending = RwSignal::new(false);
    if let Some(message) = message {
        set_error(errors, message);
    }
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let input = LoginInput {
            email: email.get_untracked().trim().to_owned(),
            password: password.get_untracked(),
        };
        sending.set(true);
        spawn_local(async move {
            match admin::login(input).await {
                Ok(_) => refresh.run(()),
                Err(error) => set_error(errors, error),
            }
            sending.set(false);
        });
    };
    view! {
        <main class="mx-auto grid min-h-dvh max-w-sm content-center px-4 py-12">
            <a href=url("/") aria-label="Retour au site">
                <Logo />
            </a>
            <h1 class="mt-8 mb-6 text-3xl">"Administration"</h1>
            <form class="space-y-5" on:submit=submit>
                <FormError errors />
                <TextField
                    name="email"
                    label="E-mail"
                    value=email
                    errors
                    required=true
                    kind="email"
                    autocomplete="username"
                />
                <TextField
                    name="password"
                    label="Mot de passe"
                    value=password
                    errors
                    required=true
                    kind="password"
                    autocomplete="current-password"
                />
                <button type="submit" class="btn-primary w-full" disabled=move || sending.get()>
                    "Se connecter"
                </button>
            </form>
        </main>
    }
}
