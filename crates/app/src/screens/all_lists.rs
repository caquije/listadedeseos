use leptos::prelude::*;
use participantes::{Group, Participant, by_group, find};

use super::list_of::ListOf;
use super::{LOAD_ERROR, Me, Refresh, ServiceHandle, View, bump};
use crate::ds::notice::Notice;

/// Nombres con su número de deseos. En pantallas anchas la lista elegida se ve a la derecha.
#[component]
pub fn AllLists(view: RwSignal<View>, me: Me, refresh: Refresh) -> impl IntoView {
    let service = expect_context::<ServiceHandle>();
    let counts = LocalResource::new(move || {
        refresh.track();
        let service = service.get_value();
        async move { service.counts().await }
    });
    let selected = move || match view.get() {
        View::ListOf(id) => Some(id),
        _ => None,
    };
    let open = move |p: &'static Participant| {
        if me.get_untracked().is_some_and(|m| m.id == p.id) {
            view.set(View::MyList);
        } else {
            view.set(View::ListOf(p.id));
        }
    };
    let group = move |group: Group| {
        by_group(group)
            .map(|p| {
                let count = move || match counts.get() {
                    Some(Ok(map)) => map.get(&p.id).copied().unwrap_or(0),
                    _ => 0,
                };
                let loaded = move || matches!(counts.get(), Some(Ok(_)));
                view! {
                    <li>
                        <button
                            type="button"
                            class="person-btn"
                            aria-current=move || (selected() == Some(p.id)).then_some("true")
                            on:click=move |_| open(p)
                        >
                            <span>{p.name}</span>
                            {move || {
                                loaded()
                                    .then(|| {
                                        view! {
                                            <span class="person-btn__count">
                                                {count()}
                                                <span class="sr-only">" deseos"</span>
                                            </span>
                                        }
                                    })
                            }}
                        </button>
                    </li>
                }
            })
            .collect_view()
    };
    view! {
        <div class="columns" class:columns--detail=move || selected().is_some()>
            <nav class="names stack" aria-label="Personas">
                {move || {
                    matches!(counts.get(), Some(Err(_)))
                        .then(|| {
                            view! { <Notice message=LOAD_ERROR on_retry=move |()| bump(refresh) /> }
                        })
                }}
                <ul class="person-list">{group(Group::Plays)}</ul>
                <h3 class="subtitle">"Los peques (solo reciben)"</h3>
                <ul class="person-list">{group(Group::ReceivesOnly)}</ul>
            </nav>
            <div class="pane">
                {move || {
                    selected()
                        .and_then(|id| find(id.as_str()))
                        .map(|person| view! { <ListOf person=person view=view me=me refresh=refresh /> })
                }}
            </div>
        </div>
    }
}
