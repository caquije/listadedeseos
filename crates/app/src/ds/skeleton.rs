use leptos::prelude::*;

#[component]
pub fn SkeletonCards(count: usize) -> impl IntoView {
    view! {
        <div class="stack" aria-hidden="true">
            {(0..count).map(|_| view! { <div class="skeleton"></div> }).collect_view()}
        </div>
    }
}
