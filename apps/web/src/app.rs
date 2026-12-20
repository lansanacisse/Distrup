use crate::{
    components::base_path,
    layouts::{AdminLayout, PublicLayout},
    pages::{
        NotFound, about, admin, association_detail, associations, configuration, favorites, home,
        registrations, reports, settings, suggestions, support,
    },
    services::{
        favorites::{BrowserStore, Favorites},
        registrations::Registrations,
    },
};
use leptos::prelude::*;
use leptos_meta::provide_meta_context;
use leptos_router::{
    components::{ParentRoute, Route, Router, Routes},
    path,
};

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    Favorites::provide(BrowserStore);
    Registrations::provide();

    view! {
        <Router base=base_path()>
            <Routes fallback=NotFound>
                <ParentRoute path=path!("/admin") view=AdminLayout>
                    <Route path=path!("") view=admin::dashboard::Dashboard />
                    <Route path=path!("associations") view=admin::associations::List />
                    <Route path=path!("associations/nouvelle") view=admin::editor::New />
                    <Route path=path!("associations/:id") view=admin::editor::Edit />
                    <Route path=path!("villes") view=admin::cities::Cities />
                    <Route path=path!("suggestions") view=admin::suggestions::Suggestions />
                    <Route path=path!("signalements") view=admin::reports::Reports />
                    <Route path=path!("historique") view=admin::history::History />
                </ParentRoute>
                <ParentRoute path=path!("") view=PublicLayout>
                    <Route path=path!("") view=home::Home />
                    <Route path=path!("associations") view=associations::Associations />
                    <Route
                        path=path!("associations/:slug")
                        view=association_detail::AssociationDetail
                    />
                    <Route path=path!("inscriptions") view=registrations::RegistrationsPage />
                    <Route path=path!("favoris") view=favorites::FavoritesPage />
                    <Route path=path!("proposer") view=suggestions::Suggest />
                    <Route path=path!("signaler") view=reports::ReportPage />
                    <Route path=path!("a-propos") view=about::About />
                    <Route path=path!("aide") view=about::Help />
                    <Route path=path!("reglages") view=settings::Settings />
                    <Route path=path!("configuration") view=configuration::Configuration />
                    <Route path=path!("confidentialite") view=about::Privacy />
                    <Route path=path!("soutenir") view=support::Support />
                    <Route path=path!("mentions-legales") view=about::Legal />
                    <Route path=path!("*any") view=NotFound />
                </ParentRoute>
            </Routes>
        </Router>
    }
}
