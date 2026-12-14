use leptos::prelude::*;

use super::{Me, View};
use crate::ds::tabs::{SegmentedTabs, Tab};

#[component]
pub fn Header(view: RwSignal<View>, me: Me) -> impl IntoView {
    let selected = Signal::derive(move || match view.get() {
        View::AllLists | View::ListOf(_) => Tab::AllLists,
        View::ChooseName | View::MyList => Tab::MyList,
    });
    let on_select = move |tab: Tab| {
        view.set(match tab {
            Tab::MyList if me.get_untracked().is_some() => View::MyList,
            Tab::MyList => View::ChooseName,
            Tab::AllLists => View::AllLists,
        });
    };
    view! {
        <header class="hero">
            <p class="hero__eyebrow">"Amigo secreto · Navidad 2026"</p>
            <h1>"Listas de deseos"</h1>
            <p class="hero__rules">"Intercambio el 24/12 · Mínimo S/ 50 o $15"</p>
        </header>
        {move || {
            (view.get() != View::ChooseName)
                .then(|| view! { <SegmentedTabs selected=selected on_select=on_select /> })
        }}
    }
}
