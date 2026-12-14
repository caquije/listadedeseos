use leptos::prelude::*;

#[component]
pub fn Field(
    label: &'static str,
    value: RwSignal<String>,
    #[prop(default = false)] multiline: bool,
    max_chars: usize,
    /// Campo de enlace: teclado de URL y sin autocorrección ni mayúscula inicial.
    #[prop(default = false)]
    url: bool,
    #[prop(into, default = Signal::stored(None))] error: Signal<Option<String>>,
) -> impl IntoView {
    let id = format!("campo-{}", label.to_lowercase().replace(' ', "-"));
    let error_id = format!("{id}-error");
    let invalid = move || error.get().is_some().to_string();
    let describedby = {
        let error_id = error_id.clone();
        move || error.get().is_some().then(|| error_id.clone())
    };
    let on_input = move |ev| {
        // Se cuentan caracteres, no bytes.
        let text: String = event_target_value(&ev).chars().take(max_chars).collect();
        value.set(text);
    };
    let control = if multiline {
        view! {
            <textarea
                id=id.clone()
                class="field__input"
                rows="4"
                aria-invalid=invalid
                aria-describedby=describedby
                prop:value=move || value.get()
                on:input=on_input
            ></textarea>
        }
        .into_any()
    } else {
        let input = view! {
            <input
                id=id.clone()
                class="field__input"
                type=if url { "url" } else { "text" }
                inputmode=url.then_some("url")
                autocapitalize=url.then_some("off")
                spellcheck=url.then_some("false")
                aria-invalid=invalid
                aria-describedby=describedby
                prop:value=move || value.get()
                on:input=on_input
            />
        };
        input.attr("autocorrect", url.then_some("off")).into_any()
    };
    view! {
        <div class="field">
            <label class="field__label" for=id>{label}</label>
            {control}
            <div class="field__meta">
                <span class="field__error" id=error_id role="alert">
                    {move || error.get()}
                </span>
                <span>{move || format!("{}/{}", value.get().chars().count(), max_chars)}</span>
            </div>
        </div>
    }
}
