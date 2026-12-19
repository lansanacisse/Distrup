//! Associations favorites, sans compte.

use super::{directory::may_exist, local};
use leptos::prelude::*;
use std::sync::Arc;
use uuid::Uuid;

/// Lieu de conservation des favoris. Un futur compte utilisateur fournira une
/// seconde implémentation, synchronisée avec le serveur.
pub trait FavoritesStore: Send + Sync {
    fn load(&self) -> Vec<Uuid>;
    fn save(&self, ids: &[Uuid]);
}

pub struct BrowserStore;

const KEY: &str = "distrup.favorites";

impl FavoritesStore for BrowserStore {
    fn load(&self) -> Vec<Uuid> {
        let mut ids: Vec<Uuid> = local::read(KEY).unwrap_or_default();
        ids.retain(|id| may_exist(*id));
        ids
    }

    fn save(&self, ids: &[Uuid]) {
        local::write(KEY, &ids);
    }
}

#[derive(Clone, Copy)]
pub struct Favorites {
    ids: RwSignal<Vec<Uuid>>,
    store: StoredValue<Arc<dyn FavoritesStore>>,
}

impl Favorites {
    pub fn provide(store: impl FavoritesStore + 'static) {
        let store: Arc<dyn FavoritesStore> = Arc::new(store);
        provide_context(Self {
            ids: RwSignal::new(store.load()),
            store: StoredValue::new(store),
        });
    }

    pub fn expect() -> Self {
        expect_context()
    }

    pub fn ids(self) -> Vec<Uuid> {
        self.ids.get()
    }

    pub fn count(self) -> usize {
        self.ids.with(Vec::len)
    }

    pub fn contains(self, id: Uuid) -> bool {
        self.ids.with(|ids| ids.contains(&id))
    }

    pub fn toggle(self, id: Uuid) {
        self.ids.update(|ids| {
            if ids.contains(&id) {
                ids.retain(|other| *other != id);
            } else {
                ids.push(id);
            }
        });
        self.store
            .with_value(|store| self.ids.with_untracked(|ids| store.save(ids)));
    }
}
