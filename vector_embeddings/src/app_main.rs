use leptos::{prelude::*, reactive::spawn_local};
use vector_embeddings::db;

#[component]
pub fn AppMain() -> impl IntoView {
    spawn_local(async move {
        if let Err(result) = db::seed_db().await {
            leptos::logging::log!("Err: {result}");
        }
    });
    view! {
        <div class="container">
            <h1>"Leptos"</h1>
            <p>"Your app is running."</p>
        </div>
    }
}
