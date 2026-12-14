use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    MyList,
    AllLists,
}

#[component]
pub fn SegmentedTabs(
    #[prop(into)] selected: Signal<Tab>,
    #[prop(into)] on_select: Callback<Tab>,
) -> impl IntoView {
    let tab = move |value: Tab, label: &'static str| {
        view! {
            <button
                type="button"
                role="tab"
                class="tabs__tab"
                aria-selected=move || (selected.get() == value).to_string()
                on:click=move |_| on_select.run(value)
            >
                {label}
            </button>
        }
    };
    view! {
        <div class="tabs" role="tablist">
            {tab(Tab::MyList, "Mi lista")}
            {tab(Tab::AllLists, "Ver listas")}
        </div>
    }
}
