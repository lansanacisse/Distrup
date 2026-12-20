use crate::{
    components::{Errors, FormError, Icon, Logo, PageTitle, TextField, set_error, url},
    services::{Reply, admin, is_static},
};
use distrup_shared::{AdminSession, LoginInput};
use leptos::{leptos_dom::helpers::TimeoutHandle, prelude::*, task::spawn_local};
use leptos_router::{components::Outlet, hooks::use_location};
use std::time::Duration;

const LINKS: [(&str, &str); 4] = [
    ("/admin", "Tableau de bord"),
    ("/admin/associations", "Associations"),
    ("/admin/villes", "Villes"),
    ("/admin/historique", "Historique"),
];

/// Onglets du bas, sur téléphone, comme sur le site public.
const TABS: [(&str, &str, &str); 4] = [
    ("/admin", "home", "Accueil"),
    ("/admin/associations", "store", "Associations"),
    ("/admin/villes", "pin", "Villes"),
    ("/admin/historique", "clock", "Historique"),
];

/// Avec l'API seulement : sans elle, ces messages arrivent par e-mail.
const INBOX: [(&str, &str); 2] = [
    ("/admin/suggestions", "Suggestions"),
    ("/admin/signalements", "Signalements"),
];

/// Relance le contrôle de session, par exemple quand elle a expiré.
#[derive(Clone, Copy)]
pub struct Refresh(pub Callback<()>);

/// Confirme une action réussie, sur l'écran où elle ramène.
#[derive(Clone, Copy)]
pub struct Notice(RwSignal<Option<String>>);

impl Notice {
    pub fn show(self, text: String) {
        self.0.set(Some(text));
    }
}

#[component]
fn NoticeBar(notice: Notice) -> impl IntoView {
    let Notice(text) = notice;
    // Chaque message reste affiché six secondes.
    let timer = StoredValue::new(None::<TimeoutHandle>);
    let stop = move || {
        if let Some(Some(handle)) = timer.try_update_value(Option::take) {
            handle.clear();
        }
    };
    Effect::new(move || {
        if text.with(Option::is_some) {
            stop();
            let hide = move || text.set(None);
            timer.set_value(set_timeout_with_handle(hide, Duration::from_secs(6)).ok());
        }
    });
    on_cleanup(stop);
    view! {
        <div
            role="status"
            class="pointer-events-none fixed inset-x-4 bottom-24 z-50 grid justify-items-center lg:bottom-8"
        >
            {move || {
                text.get()
                    .map(|text| {
                        view! {
                            <p class="rounded-2xl bg-plum px-5 py-3 font-medium text-white shadow-lg">
                                {text}
                            </p>
                        }
                    })
            }}
        </div>
    }
}

#[component]
pub fn AdminLayout() -> impl IntoView {
    crate::i18n::mark_document();
    let session = LocalResource::new(admin::session);
    provide_context(Refresh(Callback::new(move |()| session.refetch())));
    provide_context(Notice(RwSignal::new(None)));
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
    // Une fiche ouverte occupe tout l'écran du téléphone.
    let in_sheet =
        move || pathname.with(|now| now.trim_end_matches('/').contains("/admin/associations/"));
    let elsewhere = move || current("/admin").is_none();
    view! {
        <div class="min-h-dvh bg-paper lg:grid lg:grid-cols-[15rem_1fr]">
            <header class="max-lg:hidden lg:min-h-dvh lg:bg-mist">
                <div class="flex items-center justify-between gap-4 p-4 lg:block">
                    <a href=url("/admin") aria-label="Administration de Distrup">
                        <Logo />
                    </a>
                    <p class="text-sm lg:mt-3">
                        // Recharge la page, donc l'annuaire modifié.
                        <a class="link" rel="external" href=url("/")>
                            "Voir le site"
                        </a>
                    </p>
                </div>
                <nav
                    aria-label="Administration"
                    class="flex flex-col gap-1 px-2 pb-2 max-lg:hidden"
                >
                    {LINKS
                    .into_iter()
                    .chain(INBOX.into_iter().filter(|_| !is_static()))
                    .map(|(path, label)| {
                        view! {
                            <a
                                href=url(path)
                                aria-current=move || current(path)
                                class="rounded-lg px-3 py-2.5 font-medium whitespace-nowrap hover:bg-paper aria-[current]:bg-plum aria-[current]:text-white"
                            >
                                {label}
                            </a>
                        }
                    })
                    .collect_view()}
                </nav>
            </header>
            <div class="flex min-w-0 flex-col">
                <p
                    class="flex flex-wrap items-center gap-x-4 px-4 py-2 text-sm text-muted max-lg:justify-between max-lg:pt-[calc(0.5rem+env(safe-area-inset-top))] sm:px-8 lg:justify-end"
                    class=("max-lg:hidden", in_sheet)
                >
                    <span class="max-lg:w-full" class=("max-lg:hidden", elsewhere)>{session.email} ", " {session.role.label()}</span>
                    <a class="link py-2.5 lg:hidden" rel="external" href=url("/")>
                        "Voir le site"
                    </a>
                    <button type="button" class="link min-h-11" data-leaves on:click=logout>
                        "Se déconnecter"
                    </button>
                </p>
                <main
                    class="w-full max-w-5xl px-4 pt-2 pb-6 sm:px-8 lg:py-8"
                    class=("max-lg:pt-[calc(1.5rem+env(safe-area-inset-top))]", in_sheet)
                    class=("max-lg:pb-32", move || !in_sheet())
                >
                    <Outlet />
                </main>
            </div>
            <NoticeBar notice=expect_context() />
            <nav
                aria-label="Administration"
                class="fixed inset-x-0 bottom-0 z-40 bg-plum pb-[env(safe-area-inset-bottom)] lg:hidden"
                class=("hidden", in_sheet)
            >
                <ul class="mx-auto grid max-w-xl grid-cols-4 p-2">
                    {TABS
                    .map(|(path, icon, label)| {
                        view! {
                            <li>
                                <a
                                    href=url(path)
                                    aria-current=move || current(path)
                                    class="flex flex-col items-center gap-0.5 rounded-2xl py-1.5 text-xs font-medium text-white/75 transition-colors focus-visible:outline-mirabelle aria-[current]:bg-mirabelle aria-[current]:text-plum"
                                >
                                    <Icon name=icon class="size-6" />
                                    {label}
                                </a>
                            </li>
                        }
                    })
                    .collect_view()}
                </ul>
            </nav>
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
            <a class="link" href=url("/")>
                "Voir le site"
            </a>
            <h1 class="mt-4 mb-6 text-3xl">"Administration"</h1>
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
