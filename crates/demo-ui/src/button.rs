use dioxus::prelude::*;

/// Visual weight of a [`Button`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
}

#[component]
pub fn Button(
    label: String,
    onclick: EventHandler<MouseEvent>,
    #[props(default)] variant: ButtonVariant,
    #[props(default)] disabled: bool,
) -> Element {
    let class = match variant {
        ButtonVariant::Primary => "btn btn-primary",
        ButtonVariant::Secondary => "btn btn-secondary",
    };

    rsx! {
        button {
            class,
            disabled,
            onclick: move |event| onclick.call(event),
            "{label}"
        }
    }
}
