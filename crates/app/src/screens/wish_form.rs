use deseos::domain::{DESCRIPTION_MAX, LINK_MAX, TITLE_MAX};
use deseos::{ImageChange, ImageUpload, ServiceError, Wish, WishDraft, WishError};
use leptos::prelude::*;
use leptos::task::spawn_local;
use participantes::Participant;
use wasm_bindgen::JsCast;
use web_sys::{HtmlInputElement, Url};

use super::{Refresh, ServiceHandle, bump};
use crate::browser::image_resize::shrink_image;
use crate::ds::button::{Button, ButtonVariant};
use crate::ds::field::Field;
use crate::ds::notice::Notice;
use crate::ds::sheet::Sheet;

#[derive(Clone)]
pub enum FormTarget {
    Closed,
    New,
    Edit(Wish),
}

/// Foto elegida en este formulario, ya achicada, con su vista previa local.
#[derive(Clone)]
struct NewPhoto {
    upload: ImageUpload,
    preview: Option<String>,
}

fn forget_preview(photo: &Option<NewPhoto>) {
    if let Some(url) = photo.as_ref().and_then(|p| p.preview.as_deref()) {
        let _ = Url::revoke_object_url(url);
    }
}

/// Hoja con el formulario de agregar/editar deseo. El cuerpo se crea al abrir, así
/// cada apertura empieza con los campos del deseo (o vacíos).
#[component]
pub fn WishFormSheet(
    target: RwSignal<FormTarget>,
    me: &'static Participant,
    refresh: Refresh,
) -> impl IntoView {
    let saving = RwSignal::new(false);
    let open = Signal::derive(move || !matches!(target.get(), FormTarget::Closed));
    let title = Signal::derive(move || {
        match target.get() {
            FormTarget::Edit(_) => "Editar deseo",
            _ => "Agregar deseo",
        }
        .to_string()
    });
    view! {
        <Sheet
            open=open
            title=title
            on_close=move |()| {
                // Mientras guarda no se puede cerrar: se perdería el aviso de error.
                if !saving.get_untracked() {
                    target.set(FormTarget::Closed);
                }
            }
        >
            {move || match target.get() {
                FormTarget::Closed => None,
                current => Some(view! { <WishFormBody initial=current target me refresh saving /> }),
            }}
        </Sheet>
    }
}

#[component]
fn WishFormBody(
    initial: FormTarget,
    target: RwSignal<FormTarget>,
    me: &'static Participant,
    refresh: Refresh,
    saving: RwSignal<bool>,
) -> impl IntoView {
    let service = expect_context::<ServiceHandle>();
    let existing = match initial {
        FormTarget::Edit(w) => Some(w),
        _ => None,
    };
    let title = RwSignal::new(
        existing
            .as_ref()
            .map(|w| w.title.clone())
            .unwrap_or_default(),
    );
    let link = RwSignal::new(
        existing
            .as_ref()
            .and_then(|w| w.link.clone())
            .unwrap_or_default(),
    );
    let description = RwSignal::new(
        existing
            .as_ref()
            .and_then(|w| w.description.clone())
            .unwrap_or_default(),
    );
    let title_error = RwSignal::new(None::<String>);
    let link_error = RwSignal::new(None::<String>);
    let description_error = RwSignal::new(None::<String>);
    let photo_error = RwSignal::new(None::<String>);
    let general_error = RwSignal::new(None::<String>);

    // Foto: la guardada (si no se quitó) o la nueva ya achicada.
    let old_photo = RwSignal::new(existing.as_ref().and_then(|w| w.image_url.clone()));
    let had_photo = old_photo.get_untracked().is_some();
    let new_photo = RwSignal::new(None::<NewPhoto>);
    let photo_busy = RwSignal::new(false);
    // Cada elección de foto sube el contador; los resultados viejos se ignoran.
    let photo_gen = StoredValue::new(0u32);
    let file_input = NodeRef::<leptos::html::Input>::new();
    let preview_src = move || {
        new_photo
            .with(|p| p.as_ref().and_then(|p| p.preview.clone()))
            .or_else(|| old_photo.get())
    };
    let has_photo = move || new_photo.with(|p| p.is_some()) || old_photo.with(|p| p.is_some());

    on_cleanup(move || new_photo.with_untracked(forget_preview));

    let on_file = move |ev: web_sys::Event| {
        let input: HtmlInputElement = ev.target().unwrap().unchecked_into();
        let Some(file) = input.files().and_then(|files| files.get(0)) else {
            return;
        };
        photo_error.set(None);
        photo_busy.set(true);
        photo_gen.update_value(|g| *g += 1);
        let my_gen = photo_gen.get_value();
        spawn_local(async move {
            let preview = Url::create_object_url_with_blob(&file).ok();
            let result = shrink_image(file).await;
            if photo_gen.try_get_value() != Some(my_gen) {
                if let Some(url) = preview {
                    let _ = Url::revoke_object_url(&url);
                }
                return;
            }
            match result {
                Ok(upload) => {
                    new_photo.update(|slot| {
                        forget_preview(slot);
                        *slot = Some(NewPhoto { upload, preview });
                    });
                }
                Err(message) => {
                    if let Some(url) = preview {
                        let _ = Url::revoke_object_url(&url);
                    }
                    photo_error.set(Some(message));
                }
            }
            photo_busy.set(false);
        });
    };
    let remove_photo = move |()| {
        new_photo.update(|slot| {
            forget_preview(slot);
            *slot = None;
        });
        old_photo.set(None);
        photo_error.set(None);
        if let Some(input) = file_input.get_untracked() {
            input.set_value("");
        }
    };

    let clear_errors = move || {
        title_error.set(None);
        link_error.set(None);
        description_error.set(None);
        photo_error.set(None);
        general_error.set(None);
    };
    // Los errores de validación van bajo su campo; los de red, en un aviso. Nada se borra.
    let show_error = move |error: ServiceError| match error {
        ServiceError::Invalid(e) => {
            let message = Some(e.to_string());
            match e {
                WishError::TitleRequired | WishError::TitleTooLong => title_error.set(message),
                WishError::DescriptionTooLong => description_error.set(message),
                WishError::LinkTooLong | WishError::LinkInvalid => link_error.set(message),
                WishError::UnknownParticipant => general_error.set(message),
            }
        }
        ServiceError::Unavailable(ref cause) => {
            // Solo para quien depura en DevTools; el usuario ve el aviso genérico.
            leptos::logging::error!("{}", cause.0);
            general_error.set(Some(error.to_string()));
        }
    };
    // `saving` es la guarda compartida de Guardar y Borrar (evita que se crucen);
    // `deleting` solo sirve para que el botón Guardar no muestre "Guardando…" al borrar.
    let deleting = RwSignal::new(false);
    let finish = move |result: Result<(), ServiceError>| {
        saving.set(false);
        deleting.set(false);
        match result {
            Ok(()) => {
                target.set(FormTarget::Closed);
                bump(refresh);
            }
            Err(e) => show_error(e),
        }
    };

    let save = {
        let existing = existing.clone();
        move |()| {
            if saving.get_untracked() {
                return;
            }
            clear_errors();
            if photo_busy.get_untracked() {
                photo_error.set(Some(
                    "Espera un momento, estamos preparando la foto.".into(),
                ));
                return;
            }
            saving.set(true);
            let draft = WishDraft {
                title: title.get_untracked(),
                description: description.get_untracked(),
                link: link.get_untracked(),
            };
            let upload = new_photo.with_untracked(|p| p.as_ref().map(|p| p.upload.clone()));
            let removed = had_photo && old_photo.get_untracked().is_none();
            let service = service.get_value();
            let existing = existing.clone();
            spawn_local(async move {
                let result = match existing {
                    Some(current) => {
                        let change = match upload {
                            Some(up) => ImageChange::Replace(up),
                            None if removed => ImageChange::Remove,
                            None => ImageChange::Keep,
                        };
                        service.edit(&current, &draft, change).await.map(|_| ())
                    }
                    None => service
                        .add(me.id.as_str(), &draft, upload)
                        .await
                        .map(|_| ()),
                };
                finish(result);
            });
        }
    };

    let confirming = RwSignal::new(false);
    let delete = Callback::new({
        let existing = existing.clone();
        move |()| {
            let Some(current) = existing.clone() else {
                return;
            };
            if saving.get_untracked() {
                return;
            }
            clear_errors();
            saving.set(true);
            deleting.set(true);
            let service = service.get_value();
            spawn_local(async move { finish(service.remove(&current).await) });
        }
    });
    let delete_block = existing.is_some().then(|| {
        view! {
            <div class="delete">
                {move || {
                    if confirming.get() {
                        view! {
                            <p class="delete__ask">"¿Borrar este deseo?"</p>
                            <div class="row">
                                <Button
                                    variant=ButtonVariant::Primary
                                    busy=saving
                                    busy_label="Borrando…"
                                    on_click=delete
                                >
                                    "Borrar"
                                </Button>
                                <Button
                                    variant=ButtonVariant::Ghost
                                    on_click=move |()| confirming.set(false)
                                >
                                    "Cancelar"
                                </Button>
                            </div>
                        }
                            .into_any()
                    } else {
                        view! {
                            <Button
                                variant=ButtonVariant::Ghost
                                on_click=move |()| confirming.set(true)
                            >
                                "Borrar"
                            </Button>
                        }
                            .into_any()
                    }
                }}
            </div>
        }
        .into_any()
    });

    view! {
        <Field label="Título*" value=title max_chars=TITLE_MAX error=title_error />
        <Field label="Enlace" value=link max_chars=LINK_MAX url=true error=link_error />
        <Field
            label="Descripción"
            value=description
            multiline=true
            max_chars=DESCRIPTION_MAX
            error=description_error
        />
        <div class="field">
            <label class="field__label" for="campo-foto">"Foto"</label>
            {move || {
                preview_src()
                    .map(|src| {
                        view! { <img class="photo-preview" src=src alt=title.get() /> }
                    })
            }}
            <input
                id="campo-foto"
                class="field__file"
                type="file"
                accept="image/*"
                node_ref=file_input
                on:change=on_file
            />
            <div class="field__meta">
                <span class="field__error" role="alert">{move || photo_error.get()}</span>
                {move || photo_busy.get().then_some("Preparando foto…")}
            </div>
            {move || {
                has_photo()
                    .then(|| {
                        view! {
                            <div class="row">
                                <Button variant=ButtonVariant::Ghost on_click=remove_photo>
                                    "Quitar foto"
                                </Button>
                            </div>
                        }
                    })
            }}
        </div>
        {move || general_error.get().map(|m| view! { <Notice message=m /> })}
        <Button
            variant=ButtonVariant::Primary
            busy=Signal::derive(move || saving.get() && !deleting.get())
            on_click=save
        >
            "Guardar"
        </Button>
        {delete_block}
    }
}
