use dioxus::prelude::*;

#[component]
pub fn Input(
    label: String,
    value: String,
    oninput: EventHandler<String>,
    #[props(default)] placeholder: String,
) -> Element {
    rsx! {
        label { class: "field",
            span { class: "field-label", "{label}" }
            input {
                class: "field-input",
                value,
                placeholder,
                oninput: move |event| oninput.call(event.value()),
            }
        }
    }
}
