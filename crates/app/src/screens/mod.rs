//! Pantallas y recorridos. Cada pantalla recibe las señales compartidas por parámetro;
//! el servicio y el almacén de identidad llegan por contexto (`ServiceHandle`, `IdentityHandle`).

pub mod all_lists;
pub mod choose_name;
pub mod header;
pub mod list_of;
pub mod my_list;
pub mod wish_form;

use std::rc::Rc;

use deseos::{ServiceError, Wish, WishService};
use leptos::prelude::*;
use participantes::{Participant, ParticipantId};
use sesion::IdentityStore;

use crate::ds::notice::Notice;
use crate::ds::skeleton::SkeletonCards;

/// Acceso al servicio desde cualquier pantalla: `expect_context::<ServiceHandle>()`.
pub type ServiceHandle = StoredValue<Rc<WishService>, LocalStorage>;
/// Acceso al almacén de identidad: `expect_context::<IdentityHandle>()`.
pub type IdentityHandle = StoredValue<Rc<dyn IdentityStore>, LocalStorage>;
/// Quién es "yo" en este dispositivo.
pub type Me = RwSignal<Option<&'static Participant>>;
/// Contador que, al cambiar, vuelve a pedir las listas y los conteos.
pub type Refresh = RwSignal<u32>;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View {
    ChooseName,
    MyList,
    AllLists,
    ListOf(ParticipantId),
}

pub fn bump(refresh: Refresh) {
    refresh.update(|n| *n += 1);
}

pub const LOAD_ERROR: &str = "No pudimos cargar. Revisa tu conexión e inténtalo otra vez.";

/// Pinta una lista de deseos pedida al servicio: esqueleto, error con "Reintentar" o contenido.
#[component]
pub fn AsyncWishes<F, V>(
    resource: LocalResource<Result<Vec<Wish>, ServiceError>>,
    refresh: Refresh,
    render: F,
) -> impl IntoView
where
    F: Fn(Vec<Wish>) -> V + Send + Sync + 'static,
    V: IntoView + 'static,
{
    move || match resource.get() {
        None => view! { <SkeletonCards count=3 /> }.into_any(),
        Some(Err(e)) => {
            leptos::logging::error!("{e:?}");
            view! {
                <Notice message=LOAD_ERROR on_retry=move |()| bump(refresh) />
            }
            .into_any()
        }
        Some(Ok(wishes)) => render(wishes).into_any(),
    }
}
