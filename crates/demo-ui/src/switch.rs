use dioxus::prelude::*;

/// A horizontal sliding switch backed by a checkbox input.
#[component]
pub fn Switch(
    label: String,
    checked: bool,
    onchange: EventHandler<bool>,
    #[props(default)] disabled: bool,
) -> Element {
    rsx! {
        label { class: "switch",
            input {
                class: "switch-input",
                r#type: "checkbox",
                checked,
                disabled,
                onchange: move |event| onchange.call(event.checked()),
            }
            span { class: "switch-track",
                span { class: "switch-thumb" }
            }
            span { class: "switch-label", "{label}" }
        }
    }
}
