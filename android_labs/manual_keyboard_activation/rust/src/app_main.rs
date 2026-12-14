use gloo_timers::callback::Timeout;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

#[derive(Clone)]
struct Textbox {
    id: u64,
    content: String,
}

#[component]
pub fn AppMain() -> impl IntoView {
    let thing_that_happend: RwSignal<Vec<String>> = RwSignal::new(vec![]);

    let cursor_placement = RwSignal::new(0u64);
    let selected_box = RwSignal::new(0u64);
    let receiving_input = RwSignal::new(true);

    let textboxes: RwSignal<Vec<Textbox>> = RwSignal::new(
        (0..5)
            .into_iter()
            .map(|x| Textbox {
                id: x,
                content: "".to_string(),
            })
            .collect(),
    );

    let clicked_only_once = RwSignal::new(false);
    // Handles clicks on both textboxes and everything else.
    let on_other_click = move |ev: leptos::ev::MouseEvent| {
        clicked_only_once.update(|old| *old = !*old);

        let timer = StoredValue::new_local(Some(Timeout::new(200, move || {
            if clicked_only_once.get() {
                let clicked_textbox = ev
                    .target()
                    .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
                    .and_then(|element| element.closest(".textbox").ok().flatten());

                if let Some(textbox_element) = clicked_textbox {
                    let textbox_id = textbox_element
                        .get_attribute("data-id")
                        .and_then(|attribute| attribute.parse::<u64>().ok());

                    if let Some(textbox_id) = textbox_id {
                        selected_box.set(textbox_id);
                    }

                    let browser_selection = window().get_selection().ok().flatten();

                    if let Some(browser_selection) = browser_selection {
                        cursor_placement.set(browser_selection.anchor_offset() as u64);
                    }

                    receiving_input.update(|old| *old = !*old);
                } else {
                    receiving_input.set(false);
                }

                clicked_only_once.set(false);
            }
        })));

        if !clicked_only_once.get() {
            timer.set_value(None);
            clicked_only_once.set(false)
        }
    };

    view! {
        <div class="container" on:click=on_other_click>
            <div>
                <span> "Hidden textbox receiving input" </span><br/>
                <input
                    type="text"
                    style="
                        border: 1px black solid;
                        min-height: 100px;
                    "
                    id="all_input_goes_here"> </input>
                <Show
                    when=move || receiving_input.get() == true
                    fallback=|| view! {<div style="background-color: red; width: 50px; height: 50px; margin: auto"></div>}
                >
                    <div style="background-color: green; width: 50px; height: 50px; margin: auto"></div>
                </Show>

            </div>
            <div>

            <h4> "Info" </h4>
            <span>"Cursor placement: " {move || cursor_placement.get()} </span><br/>
            <span>"Selected box: " {move || selected_box.get()} </span><br/>
            </div>
            <div>
                <For
                    each=move || textboxes.get()
                    key=|textbox| textbox.id
                    children=move |textbox: Textbox| {
                      view! {
                        <BoxCmp tbox= textbox />
                      }
                    }
                  />
            </div>

        </div>
    }
}

#[component]
fn BoxCmp(tbox: Textbox) -> impl IntoView {
    view!(
        <div class="textbox" data-id=tbox.id.to_string()>
            {tbox.content}
        </div>
        <br/>
    )
}
