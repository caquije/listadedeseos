//! Raíz de composición. La app solo tiene sentido en el navegador (wasm32);
//! en nativo es un `main` vacío para que `cargo test --workspace` compile.

#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(target_arch = "wasm32")]
mod ds;
#[cfg(target_arch = "wasm32")]
mod screens;

#[cfg(target_arch = "wasm32")]
mod root {
    use std::rc::Rc;

    use deseos::WishService;
    use deseos_supabase::{SupabaseConfig, SupabaseImageStorage, SupabaseWishRepository};
    use leptos::prelude::*;
    use sesion::IdentityStore;

    use crate::browser::local_identity::LocalStorageIdentityStore;
    use crate::ds::notice::Notice;
    use crate::screens::all_lists::AllLists;
    use crate::screens::choose_name::ChooseName;
    use crate::screens::header::Header;
    use crate::screens::my_list::MyList;
    use crate::screens::{IdentityHandle, Me, Refresh, ServiceHandle, View, bump};

    /// Servicio con adaptadores en memoria, solo si falta la configuración de Supabase
    /// y se compiló con `--features demo`. Nunca reemplaza a Supabase cuando existe.
    #[cfg(feature = "demo")]
    fn fallback_service() -> Option<Rc<WishService>> {
        use deseos::memory::{InMemoryImageStorage, InMemoryWishRepository};

        let service = Rc::new(WishService::new(
            Rc::new(InMemoryWishRepository::new()),
            Rc::new(InMemoryImageStorage::new()),
        ));
        seed(service.clone());
        Some(service)
    }

    /// Unos deseos de ejemplo para ver las pantallas con datos. Solo se llama desde el
    /// camino de respaldo en memoria (`--features demo` sin configuración de Supabase).
    #[cfg(feature = "demo")]
    fn seed(service: Rc<WishService>) {
        use deseos::WishDraft;

        leptos::task::spawn_local(async move {
            for (who, title, link, description) in [
                (
                    "chris",
                    "Audífonos inalámbricos",
                    "https://www.falabella.com.pe/",
                    "Los negros, si hay.",
                ),
                ("chris", "Libro de cocina peruana", "", ""),
                ("andy", "Zapatillas talla 42", "", "Para correr."),
            ] {
                let draft = WishDraft {
                    title: title.into(),
                    link: link.into(),
                    description: description.into(),
                };
                let _ = service.add(who, &draft, None).await;
            }
        });
    }

    #[cfg(not(feature = "demo"))]
    fn fallback_service() -> Option<Rc<WishService>> {
        None
    }

    fn build_service() -> Option<Rc<WishService>> {
        match SupabaseConfig::from_build_env() {
            Some(cfg) => Some(Rc::new(WishService::new(
                Rc::new(SupabaseWishRepository::new(cfg.clone())),
                Rc::new(SupabaseImageStorage::new(cfg)),
            ))),
            None => fallback_service(),
        }
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Screen {
        ChooseName,
        MyList,
        Lists,
    }

    #[component]
    fn App() -> impl IntoView {
        let identity = expect_context::<IdentityHandle>();
        let me: Me = RwSignal::new(sesion::current_identity(&*identity.get_value()));
        let view = RwSignal::new(if me.get_untracked().is_some() {
            View::MyList
        } else {
            View::ChooseName
        });
        let refresh: Refresh = RwSignal::new(0);

        // Al volver a la pestaña se recargan la lista visible y los conteos.
        window_event_listener(leptos::ev::visibilitychange, move |_| {
            if !document().hidden() {
                bump(refresh);
            }
        });

        // Solo cambia de pantalla (no de persona dentro de "Ver listas"), para no recargar de más.
        let screen = Memo::new(move |_| match view.get() {
            View::ChooseName => Screen::ChooseName,
            View::MyList => Screen::MyList,
            View::AllLists | View::ListOf(_) => Screen::Lists,
        });
        view! {
            <main class="app">
                <Header view me />
                {move || match (screen.get(), me.get()) {
                    (Screen::MyList, Some(person)) => {
                        view! { <MyList me=person view refresh /> }.into_any()
                    }
                    (Screen::Lists, _) => view! { <AllLists view me refresh /> }.into_any(),
                    _ => view! { <ChooseName view me /> }.into_any(),
                }}
            </main>
        }
    }

    pub fn run() {
        console_error_panic_hook::set_once();
        // El modo demo siembra datos (spawn_local) antes de montar la app: el ejecutor debe existir ya.
        let _ = any_spawner::Executor::init_wasm_bindgen();
        let Some(service) = build_service() else {
            leptos::mount::mount_to_body(|| {
                view! {
                    <div class="app">
                        <Notice message="Falta configurar Supabase" />
                    </div>
                }
            });
            return;
        };
        let identity: Rc<dyn IdentityStore> = Rc::new(LocalStorageIdentityStore);
        leptos::mount::mount_to_body(move || {
            // Rc no es Send/Sync: se guardan en StoredValue local (que sí es Copy + Send + Sync).
            provide_context::<ServiceHandle>(StoredValue::new_local(service.clone()));
            provide_context::<IdentityHandle>(StoredValue::new_local(identity.clone()));
            view! { <App /> }
        });
    }
}

#[cfg(target_arch = "wasm32")]
fn main() {
    root::run();
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {}
