use leptos::*;
use leptos_meta::*;

mod components;
use components::portfolio::Portfolio;

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Html lang="en" />
        <Meta name="description" content="HARUKUN portfolio" />

        <Portfolio />
    }
}
