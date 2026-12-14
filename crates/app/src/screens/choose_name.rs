use leptos::prelude::*;
use participantes::{Group, by_group};

use super::{IdentityHandle, Me, View};

#[component]
pub fn ChooseName(view: RwSignal<View>, me: Me) -> impl IntoView {
    let identity = expect_context::<IdentityHandle>();
    let pick = move |id: &'static str| {
        let store = identity.get_value();
        if let Some(person) = sesion::choose_identity(&*store, id) {
            me.set(Some(person));
            view.set(View::MyList);
        }
    };
    let grid = move |group: Group| {
        by_group(group)
            .map(|p| {
                let id = p.id.as_str();
                view! {
                    <li>
                        <button type="button" class="name-btn" on:click=move |_| pick(id)>
                            {p.name}
                        </button>
                    </li>
                }
            })
            .collect_view()
    };
    view! {
        <section class="stack">
            <h2 class="screen-title">"¿Quién eres?"</h2>
            <ul class="name-grid">{grid(Group::Plays)}</ul>
            <h3 class="subtitle">"Los peques (solo reciben)"</h3>
            <ul class="name-grid">{grid(Group::ReceivesOnly)}</ul>
        </section>
    }
}
