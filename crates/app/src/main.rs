//! Raíz de composición. La app solo tiene sentido en el navegador (wasm32);
//! en nativo es un `main` vacío para que `cargo test --workspace` compile.

#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(target_arch = "wasm32")]
mod ds;

#[cfg(target_arch = "wasm32")]
mod root {
    use std::rc::Rc;

    use deseos::{Wish, WishId, WishService};
    use deseos_supabase::{SupabaseConfig, SupabaseImageStorage, SupabaseWishRepository};
    use leptos::prelude::*;
    use participantes::ParticipantId;
    use sesion::IdentityStore;

    use crate::browser::local_identity::LocalStorageIdentityStore;
    use crate::ds::button::{Button, ButtonVariant};
    use crate::ds::field::Field;
    use crate::ds::notice::Notice;
    use crate::ds::sheet::Sheet;
    use crate::ds::skeleton::SkeletonCards;
    use crate::ds::tabs::{SegmentedTabs, Tab};
    use crate::ds::wish_card::WishCard;

    /// Acceso al servicio desde cualquier pantalla: `expect_context::<ServiceHandle>()`.
    pub type ServiceHandle = StoredValue<Rc<WishService>, LocalStorage>;
    /// Acceso al almacén de identidad: `expect_context::<IdentityHandle>()`.
    pub type IdentityHandle = StoredValue<Rc<dyn IdentityStore>, LocalStorage>;

    fn sample_wish() -> Wish {
        Wish {
            id: WishId("demo".into()),
            participant: ParticipantId("chris"),
            title: "Audífonos inalámbricos".into(),
            description: Some("Los negros, si hay.".into()),
            link: Some("https://www.falabella.com.pe/".into()),
            image_url: None,
            created_at: String::new(),
        }
    }

    /// Pantalla temporal para inspeccionar el sistema de diseño.
    #[component]
    fn Showcase() -> impl IntoView {
        let tab = RwSignal::new(Tab::MyList);
        let busy = RwSignal::new(false);
        let sheet_open = RwSignal::new(false);
        let title = RwSignal::new(String::new());
        let title_error = Signal::derive(move || {
            title
                .get()
                .trim()
                .is_empty()
                .then(|| "Escribe un título".to_string())
        });
        view! {
            <main class="app">
                <header class="hero">
                    <h1>"Listas de deseos"</h1>
                    <p>"Intercambio el 24/12 · Mínimo S/ 50 o $15"</p>
                </header>
                <SegmentedTabs selected=tab on_select=move |t| tab.set(t) />
                <div class="row">
                    <Button variant=ButtonVariant::Accent on_click=move |()| busy.set(true)>
                        "Agregar deseo"
                    </Button>
                    <Button variant=ButtonVariant::Primary busy=busy on_click=move |()| busy.set(false)>
                        "Guardar"
                    </Button>
                    <Button variant=ButtonVariant::Ghost on_click=move |()| sheet_open.set(true)>
                        "Cancelar"
                    </Button>
                </div>
                <div class="stack">
                    <WishCard wish=sample_wish() />
                    <WishCard wish=sample_wish() editable=true on_open=|_| {} />
                    <SkeletonCards count=1 />
                    <Notice message="No pudimos cargar" on_retry=|()| {} />
                </div>
                <Sheet open=sheet_open title="Agregar deseo" on_close=move |()| sheet_open.set(false)>
                    <Field label="Título" value=title max_chars=120 error=title_error />
                </Sheet>
            </main>
        }
    }

    pub fn run() {
        console_error_panic_hook::set_once();
        let Some(cfg) = SupabaseConfig::from_build_env() else {
            // Sin configuración se muestra el aviso y, por ahora, el catálogo de componentes.
            leptos::mount::mount_to_body(|| {
                view! {
                    <div class="app">
                        <Notice message="Falta configurar Supabase" />
                    </div>
                    <Showcase />
                }
            });
            return;
        };
        let service = Rc::new(WishService::new(
            Rc::new(SupabaseWishRepository::new(cfg.clone())),
            Rc::new(SupabaseImageStorage::new(cfg)),
        ));
        let identity: Rc<dyn IdentityStore> = Rc::new(LocalStorageIdentityStore);
        leptos::mount::mount_to_body(move || {
            // Rc no es Send/Sync: se guardan en StoredValue local (que sí es Copy + Send + Sync).
            provide_context::<ServiceHandle>(StoredValue::new_local(service.clone()));
            provide_context::<IdentityHandle>(StoredValue::new_local(identity.clone()));
            view! { <Showcase /> }
        });
    }
}

#[cfg(target_arch = "wasm32")]
fn main() {
    root::run();
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {}
