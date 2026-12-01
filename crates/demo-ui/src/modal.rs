use dioxus::prelude::*;

/// A modal panel rendered over a dimmed backdrop.
///
/// Clicking the backdrop or the close button calls `onclose`. Clicks inside the
/// panel are stopped so they do not dismiss it.
#[component]
pub fn Modal(title: String, children: Element, onclose: EventHandler<()>) -> Element {
    rsx! {
        div {
            class: "modal-backdrop",
            onclick: move |_| onclose.call(()),
            div {
                class: "modal",
                role: "dialog",
                "aria-modal": "true",
                onclick: move |event| event.stop_propagation(),
                div { class: "modal-header",
                    h2 { class: "modal-title", "{title}" }
                    button {
                        class: "icon-btn",
                        r#type: "button",
                        "aria-label": "Close",
                        onclick: move |_| onclose.call(()),
                        "×"
                    }
                }
                div { class: "modal-body", {children} }
            }
        }
    }
}
