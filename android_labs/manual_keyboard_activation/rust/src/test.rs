use leptos::prelude::*;

#[component]
pub fn Cmp() -> impl IntoView {
    view!(
        <div style="
            display: flex;
            align-items: center;
            height: 100vh;
        ">
            <div style="
                border: 1px black solid;
                margin: auto;
                width: 500px;
            "
            on:click=move |_| {
                if let Some(sel) = window().get_selection().ok().flatten() {
                    leptos::logging::log!("{}", sel.anchor_offset());
                }
            }
            >
                "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur"
            </div>
        </div>
    )
}
