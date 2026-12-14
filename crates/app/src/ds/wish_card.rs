use deseos::Wish;
use leptos::prelude::*;

#[component]
pub fn WishCard(
    wish: Wish,
    #[prop(default = false)] editable: bool,
    #[prop(optional, into)] on_open: Option<Callback<Wish>>,
) -> impl IntoView {
    let opened = wish.clone();
    let Wish {
        title,
        description,
        link,
        image_url,
        ..
    } = wish;
    let photo = image_url.map(|src| {
        view! { <img class="wish__photo" src=src alt=title.clone() width="72" height="72" /> }
    });
    let store_link = link.map(|href| {
        view! {
            <a class="wish__link" href=href target="_blank" rel="noopener noreferrer">
                "Ver en la tienda ↗"
            </a>
        }
    });
    let text = view! {
        <span class="wish__title">{title}</span>
        {description.map(|d| view! { <span class="wish__desc">{d}</span> })}
    };
    if editable {
        // Toda la tarjeta es un botón; el enlace externo no puede ir dentro de él.
        view! {
            <div class="wish-card">
                <button
                    type="button"
                    class="wish"
                    on:click=move |_| {
                        if let Some(cb) = on_open {
                            cb.run(opened.clone());
                        }
                    }
                >
                    {photo}
                    <span class="wish__body">{text}</span>
                </button>
                {store_link}
            </div>
        }
        .into_any()
    } else {
        view! {
            <article class="wish">
                {photo}
                <div class="wish__body">{text} {store_link}</div>
            </article>
        }
        .into_any()
    }
}
