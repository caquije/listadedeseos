//! Identidad por dispositivo: qué participante es "yo" en este navegador.

use std::cell::RefCell;

use participantes::{Participant, find};

/// Almacén del id elegido en este dispositivo (p. ej. localStorage en el navegador).
pub trait IdentityStore {
    fn load(&self) -> Option<String>;
    fn save(&self, id: &str);
    fn clear(&self);
}

/// Almacén en memoria, para pruebas y para usar sin navegador.
#[derive(Default)]
pub struct MemoryIdentityStore {
    slot: RefCell<Option<String>>,
}

impl IdentityStore for MemoryIdentityStore {
    fn load(&self) -> Option<String> {
        self.slot.borrow().clone()
    }

    fn save(&self, id: &str) {
        *self.slot.borrow_mut() = Some(id.to_owned());
    }

    fn clear(&self) {
        *self.slot.borrow_mut() = None;
    }
}

/// Participante guardado en este dispositivo. Si el id guardado ya no existe
/// en el directorio, se borra y se devuelve `None`.
pub fn current_identity(store: &dyn IdentityStore) -> Option<&'static Participant> {
    let saved = store.load()?;
    match find(&saved) {
        Some(participant) => Some(participant),
        None => {
            store.clear();
            None
        }
    }
}

/// Guarda `id` como identidad solo si existe en el directorio.
pub fn choose_identity(store: &dyn IdentityStore, id: &str) -> Option<&'static Participant> {
    let participant = find(id)?;
    store.save(id);
    Some(participant)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_identity_by_default() {
        let store = MemoryIdentityStore::default();
        assert_eq!(current_identity(&store), None);
    }

    #[test]
    fn choose_then_current_returns_it() {
        let store = MemoryIdentityStore::default();
        let chosen = choose_identity(&store, "chris").expect("chris existe");
        assert_eq!(chosen.id.as_str(), "chris");
        assert_eq!(
            current_identity(&store).map(|p| p.id.as_str()),
            Some("chris")
        );
    }

    #[test]
    fn unknown_saved_id_is_cleared() {
        let store = MemoryIdentityStore::default();
        store.save("ex-participante");
        assert_eq!(current_identity(&store), None);
        assert_eq!(store.load(), None);
    }

    #[test]
    fn choosing_unknown_id_saves_nothing() {
        let store = MemoryIdentityStore::default();
        assert_eq!(choose_identity(&store, "ex-participante"), None);
        assert_eq!(store.load(), None);
    }
}
