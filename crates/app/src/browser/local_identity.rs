use sesion::IdentityStore;
use web_sys::Storage;

const KEY: &str = "lista-deseos.yo";

/// Guarda la identidad en `localStorage`. Si el navegador lo bloquea, no hace nada.
pub struct LocalStorageIdentityStore;

fn storage() -> Option<Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

impl IdentityStore for LocalStorageIdentityStore {
    fn load(&self) -> Option<String> {
        storage()?.get_item(KEY).ok().flatten()
    }

    fn save(&self, id: &str) {
        if let Some(s) = storage() {
            let _ = s.set_item(KEY, id);
        }
    }

    fn clear(&self) {
        if let Some(s) = storage() {
            let _ = s.remove_item(KEY);
        }
    }
}
