use dioxus::prelude::*;

use crate::button::{Button, ButtonVariant};
use crate::modal::Modal;

/// A modal that asks the user to confirm or cancel an action.
///
/// The caller owns the wording and the meaning of the callbacks.
#[component]
pub fn ConfirmDialog(
    title: String,
    message: String,
    confirm_label: String,
    cancel_label: String,
    onconfirm: EventHandler<()>,
    oncancel: EventHandler<()>,
    #[props(default)] error: Option<String>,
) -> Element {
    rsx! {
        Modal {
            title,
            onclose: move |_| oncancel.call(()),
            p { class: "modal-message", "{message}" }
            if let Some(error) = error {
                p { class: "error", "{error}" }
            }
            div { class: "modal-actions",
                Button {
                    label: cancel_label,
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| oncancel.call(()),
                }
                Button {
                    label: confirm_label,
                    onclick: move |_| onconfirm.call(()),
                }
            }
        }
    }
}
