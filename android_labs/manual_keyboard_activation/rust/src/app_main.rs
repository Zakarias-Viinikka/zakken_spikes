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

    // Runs for every click that bubbles up to the container, including clicks
    // on a textbox. The BoxCmp handler already handled those, so skip them.
    let on_other_click = move |ev: leptos::ev::MouseEvent| {
        'block: {
            let in_textbox = ev
                .target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                .and_then(|el| el.closest(".textbox").ok().flatten())
                .is_some();

            if in_textbox {
                break 'block;
            }

            // anything other than a textbox was clicked
            receiving_input.set(false);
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
                        <BoxCmp
                            tbox= textbox
                            cursor= cursor_placement
                            selected_box= selected_box
                            keyboard_status= receiving_input
                        />
                      }
                    }
                  />
            </div>

        </div>
    }
}

#[component]
fn BoxCmp(
    tbox: Textbox,
    cursor: RwSignal<u64>,
    selected_box: RwSignal<u64>,
    keyboard_status: RwSignal<bool>,
) -> impl IntoView {
    view!(
        <div
            class="textbox"
            on:click=move |_| {
                selected_box.set(tbox.id);

                if let Some(sel) = window().get_selection().ok().flatten() {
                    cursor.set(sel.anchor_offset() as u64);
                }

                keyboard_status.update(|old| *old = !*old);
            }
        >
            {tbox.content}
        </div>
        <br/>
    )
}
