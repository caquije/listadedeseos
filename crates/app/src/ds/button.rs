use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    Accent,
    Primary,
    Ghost,
}

impl ButtonVariant {
    fn class(self) -> &'static str {
        match self {
            Self::Accent => "btn btn--accent",
            Self::Primary => "btn btn--primary",
            Self::Ghost => "btn btn--ghost",
        }
    }
}

#[component]
pub fn Button(
    variant: ButtonVariant,
    #[prop(into, default = Signal::stored(false))] busy: Signal<bool>,
    #[prop(into)] on_click: Callback<()>,
    children: Children,
) -> impl IntoView {
    view! {
        <button
            type="button"
            class=variant.class()
            disabled=move || busy.get()
            on:click=move |_| on_click.run(())
        >
            {move || busy.get().then_some("Guardando…")}
            <span style:display=move || if busy.get() { "none" } else { "inline" }>{children()}</span>
        </button>
    }
}
