use leptos::{prelude::*, reactive::spawn_local};
use vector_embeddings::db::{
    self,
    db_core::{self, SemanticSearchResult},
};

#[component]
pub fn AppMain() -> impl IntoView {
    spawn_local(async move {
        if let Err(result) = db::init::seed_db().await {
            leptos::logging::log!("Err: {result}");
        }
    });

    let search_results = RwSignal::new(Vec::<SemanticSearchResult>::new());
    let search_error = RwSignal::new(None::<String>);
    let recalc_status = RwSignal::new(None::<String>);
    let latest_search_request_id = RwSignal::new(0u32);

    let run_search = move |query: String| {
        let request_id = latest_search_request_id.get_untracked() + 1;
        latest_search_request_id.set(request_id);

        if query.trim().is_empty() {
            search_error.set(None);
            search_results.set(Vec::new());
            return;
        }

        spawn_local(async move {
            let outcome = db_core::semantic_search(query).await;
            if latest_search_request_id.get_untracked() != request_id {
                return;
            }
            match outcome {
                Ok(results) => {
                    search_error.set(None);
                    search_results.set(results);
                }
                Err(e) => {
                    search_results.set(Vec::new());
                    search_error.set(Some(format!("{e:#}")));
                }
            }
        });
    };

    view! {
        <div class="container">
            <h1>"Leptos"</h1>
            <button on:click=move |_| {
                recalc_status.set(Some("recalculating...".to_string()));
                spawn_local(async move {
                    match db_core::recalc_embeds().await {
                        Ok(()) => recalc_status.set(Some("recalc done".to_string())),
                        Err(e) => recalc_status.set(Some(format!("recalc failed: {e:#}"))),
                    }
                });
            }>"recalc all embed values"</button>
            {move || recalc_status.get().map(|s| view! { <p>{s}</p> })}

            <div>
                <input
                    type="text"
                    placeholder="semantic search"
                    on:input=move |ev| run_search(event_target_value(&ev))
                />
            </div>

            {move || search_error.get().map(|e| view! { <p>{e}</p> })}

            <ul>
                {move || {
                    search_results
                        .get()
                        .into_iter()
                        .map(|result| {
                            view! {
                                <li>{result.page_id}": "{format!("{:.3}", result.match_value)}</li>
                            }
                        })
                        .collect_view()
                }}
            </ul>
        </div>
    }
}