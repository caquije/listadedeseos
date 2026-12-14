use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlDialogElement;

use super::button::{Button, ButtonVariant};

#[component]
pub fn Sheet(
    #[prop(into)] open: Signal<bool>,
    #[prop(into)] title: Signal<String>,
    #[prop(into)] on_close: Callback<()>,
    children: Children,
) -> impl IntoView {
    let dialog = NodeRef::<leptos::html::Dialog>::new();
    Effect::new(move |_| {
        let Some(el) = dialog.get() else { return };
        let el: HtmlDialogElement = el.unchecked_into();
        if open.get() {
            if !el.open() {
                let _ = el.show_modal();
            }
        } else if el.open() {
            el.close();
        }
    });
    view! {
        <dialog
            node_ref=dialog
            class="sheet"
            aria-label=move || title.get()
            // Escape dispara `cancel`: lo manejamos nosotros para mantener el estado en sync.
            on:cancel=move |ev: web_sys::Event| {
                ev.prevent_default();
                on_close.run(());
            }
        >
            <div class="sheet__head">
                <h2 class="sheet__title">{move || title.get()}</h2>
                <Button variant=ButtonVariant::Ghost on_click=on_close>"Volver"</Button>
            </div>
            <div class="sheet__body">{children()}</div>
        </dialog>
    }
}
