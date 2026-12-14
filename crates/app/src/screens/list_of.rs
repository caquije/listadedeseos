use leptos::prelude::*;
use participantes::Participant;

use super::{AsyncWishes, Me, Refresh, ServiceHandle, View};
use crate::ds::button::{Button, ButtonVariant};
use crate::ds::wish_card::WishCard;

/// Lista de otra persona, solo lectura. Si es la persona elegida, redirige a "Mi lista".
#[component]
pub fn ListOf(
    person: &'static Participant,
    view: RwSignal<View>,
    me: Me,
    refresh: Refresh,
) -> impl IntoView {
    let service = expect_context::<ServiceHandle>();
    Effect::new(move |_| {
        if me.get().is_some_and(|m| m.id == person.id) {
            view.set(View::MyList);
        }
    });
    let wishes = LocalResource::new(move || {
        refresh.track();
        let service = service.get_value();
        async move { service.list(person.id).await }
    });
    view! {
        <section class="stack">
            <div class="back">
                <Button variant=ButtonVariant::Ghost on_click=move |()| view.set(View::AllLists)>
                    "Volver"
                </Button>
            </div>
            <h2 class="screen-title">{person.name}</h2>
            <AsyncWishes
                resource=wishes
                refresh=refresh
                render=move |list| {
                    if list.is_empty() {
                        view! { <p class="empty">{format!("{} todavía no agregó deseos", person.name)}</p> }
                            .into_any()
                    } else {
                        view! {
                            <div class="stack">
                                {list
                                    .into_iter()
                                    .map(|w| view! { <WishCard wish=w /> })
                                    .collect_view()}
                            </div>
                        }
                            .into_any()
                    }
                }
            />
        </section>
    }
}
