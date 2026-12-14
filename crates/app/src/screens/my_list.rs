use leptos::prelude::*;
use participantes::Participant;

use super::wish_form::{FormTarget, WishFormSheet};
use super::{AsyncWishes, Refresh, ServiceHandle, View};
use crate::ds::button::{Button, ButtonVariant};
use crate::ds::wish_card::WishCard;

#[component]
pub fn MyList(me: &'static Participant, view: RwSignal<View>, refresh: Refresh) -> impl IntoView {
    let service = expect_context::<ServiceHandle>();
    let wishes = LocalResource::new(move || {
        refresh.track();
        let service = service.get_value();
        async move { service.list(me.id).await }
    });
    let form = RwSignal::new(FormTarget::Closed);
    let is_empty = move || matches!(wishes.get(), Some(Ok(w)) if w.is_empty());
    let open_new = move |()| form.set(FormTarget::New);
    view! {
        <section class="stack">
            <div class="who">
                <span class="who__label">"Eres"</span>
                <button type="button" class="who__btn" on:click=move |_| view.set(View::ChooseName)>
                    {me.name}
                    <svg class="who__chevron" viewBox="0 0 12 12" width="12" height="12" aria-hidden="true">
                        <path d="M2 4l4 4 4-4" fill="none" stroke="currentColor" stroke-width="2" />
                    </svg>
                </button>
            </div>
            {move || {
                (!is_empty())
                    .then(|| {
                        view! {
                            <Button variant=ButtonVariant::Accent on_click=open_new>
                                "Agregar deseo"
                            </Button>
                        }
                    })
            }}
            <AsyncWishes
                resource=wishes
                refresh=refresh
                render=move |list| {
                    if list.is_empty() {
                        view! {
                            <div class="empty">
                                <p>"Aún no tienes deseos"</p>
                                <Button variant=ButtonVariant::Accent on_click=open_new>
                                    "Agregar deseo"
                                </Button>
                            </div>
                        }
                            .into_any()
                    } else {
                        view! {
                            <div class="stack">
                                {list
                                    .into_iter()
                                    .map(|w| {
                                        view! {
                                            <WishCard
                                                wish=w
                                                editable=true
                                                on_open=move |w| form.set(FormTarget::Edit(w))
                                            />
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        }
                            .into_any()
                    }
                }
            />
            <WishFormSheet target=form me=me refresh=refresh />
        </section>
    }
}
