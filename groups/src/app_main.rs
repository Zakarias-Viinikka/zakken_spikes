use leptos::prelude::*;

#[derive(Clone)]
struct Block {
    id: u64,
    kind: BlockKind,
}

#[derive(Clone)]
enum BlockKind {
    Text { content: String },
    Group { children: Vec<Block> },
}

fn text_seed(id: u64) -> Block {
    Block {
        id,
        kind: BlockKind::Text {
            content: format!("text {id}"),
        },
    }
}

#[component]
pub fn AppMain() -> impl IntoView {
    let blocks: RwSignal<Vec<Block>> = RwSignal::new(vec![
        text_seed(0),
        Block {
            id: 1,
            kind: BlockKind::Group {
                children: vec![text_seed(2), text_seed(3), text_seed(4)],
            },
        },
        text_seed(5),
        text_seed(6),
    ]);

    view! {
        <div class="container">
            <For
                each=move || blocks.get()
                key=|block| block.id
                children=|block| view! { <BlockView block=block /> }
            />
        </div>
    }
}

#[component]
fn BlockView(block: Block) -> impl IntoView {
    match block.kind {
        BlockKind::Text { content } => view! { <div>{content}</div> }.into_any(),
        BlockKind::Group { children } => {
            let collapsed = RwSignal::new(false);
            view! {
                <div class="group" style="border: 1px solid #888; padding: 8px; margin: 4px 0;">
                    <button on:click=move |_| collapsed.update(|c| *c = !*c)>
                        {move || if collapsed.get() { "show" } else { "hide" }}
                    </button>
                    <div style:display=move || if collapsed.get() { "none" } else { "block" }>
                        <For
                            each=move || children.clone()
                            key=|child| child.id
                            children=|child| view! { <BlockView block=child /> }
                        />
                    </div>
                </div>
            }
            .into_any()
        }
    }
}