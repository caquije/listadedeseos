use leptos::prelude::*;

use super::button::{Button, ButtonVariant};

#[component]
pub fn Notice(
    #[prop(into)] message: String,
    #[prop(optional, into)] on_retry: Option<Callback<()>>,
) -> impl IntoView {
    view! {
        <div class="notice" role="alert">
            <span>{message}</span>
            {on_retry
                .map(|retry| {
                    view! { <Button variant=ButtonVariant::Primary on_click=retry>"Reintentar"</Button> }
                })}
        </div>
    }
}
