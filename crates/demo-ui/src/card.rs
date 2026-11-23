use dioxus::prelude::*;

#[component]
pub fn Card(title: String, children: Element) -> Element {
    rsx! {
        section { class: "card",
            h2 { class: "card-title", "{title}" }
            div { class: "card-body", {children} }
        }
    }
}
