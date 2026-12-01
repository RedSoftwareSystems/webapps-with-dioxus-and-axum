use demo_ui::{Button, ButtonVariant, Card, ConfirmDialog, Input, Modal, Switch};
use dioxus::prelude::*;

fn render(app: fn() -> Element) -> String {
    let mut vdom = VirtualDom::new(app);
    vdom.rebuild_in_place();
    dioxus_ssr::render(&vdom)
}

#[test]
fn button_renders_label_and_primary_class() {
    fn app() -> Element {
        rsx! {
            Button { label: "Save", onclick: move |_| {} }
        }
    }

    let html = render(app);

    assert!(html.contains("Save"), "html: {html}");
    assert!(html.contains("btn-primary"), "html: {html}");
}

#[test]
fn button_renders_secondary_class() {
    fn app() -> Element {
        rsx! {
            Button {
                label: "Cancel",
                variant: ButtonVariant::Secondary,
                onclick: move |_| {},
            }
        }
    }

    let html = render(app);

    assert!(html.contains("btn-secondary"), "html: {html}");
}

#[test]
fn card_renders_title_and_children() {
    fn app() -> Element {
        rsx! {
            Card { title: "Details",
                p { "Body text" }
            }
        }
    }

    let html = render(app);

    assert!(html.contains("Details"), "html: {html}");
    assert!(html.contains("Body text"), "html: {html}");
}

#[test]
fn modal_renders_title_children_and_dialog_role() {
    fn app() -> Element {
        rsx! {
            Modal { title: "Delete ticket", onclose: move |_| {},
                p { "Are you sure?" }
            }
        }
    }

    let html = render(app);

    assert!(html.contains("Delete ticket"), "html: {html}");
    assert!(html.contains("Are you sure?"), "html: {html}");
    assert!(html.contains("role=\"dialog\""), "html: {html}");
}

#[test]
fn confirm_dialog_renders_message_and_labels() {
    fn app() -> Element {
        rsx! {
            ConfirmDialog {
                title: "Delete ticket",
                message: "This cannot be undone.",
                confirm_label: "Delete",
                cancel_label: "Cancel",
                onconfirm: move |_| {},
                oncancel: move |_| {},
            }
        }
    }

    let html = render(app);

    assert!(html.contains("This cannot be undone."), "html: {html}");
    assert!(html.contains("Delete"), "html: {html}");
    assert!(html.contains("Cancel"), "html: {html}");
}

#[test]
fn confirm_dialog_renders_error() {
    fn app() -> Element {
        rsx! {
            ConfirmDialog {
                title: "Delete ticket",
                message: "This cannot be undone.",
                confirm_label: "Delete",
                cancel_label: "Cancel",
                error: Some("Ticket not found".to_string()),
                onconfirm: move |_| {},
                oncancel: move |_| {},
            }
        }
    }

    let html = render(app);

    assert!(html.contains("Ticket not found"), "html: {html}");
}

#[test]
fn switch_renders_label_and_checked_state() {
    fn app() -> Element {
        rsx! {
            Switch { label: "Done", checked: true, onchange: move |_| {} }
        }
    }

    let html = render(app);

    assert!(html.contains("Done"), "html: {html}");
    assert!(html.contains("type=\"checkbox\""), "html: {html}");
    assert!(html.contains("checked"), "html: {html}");
}

#[test]
fn switch_renders_disabled_state() {
    fn app() -> Element {
        rsx! {
            Switch {
                label: "Done",
                checked: false,
                disabled: true,
                onchange: move |_| {},
            }
        }
    }

    let html = render(app);

    assert!(html.contains("disabled"), "html: {html}");
}

#[test]
fn input_renders_disabled_state() {
    fn app() -> Element {
        rsx! {
            Input {
                label: "Details",
                value: "Locked",
                disabled: true,
                oninput: move |_| {},
            }
        }
    }

    let html = render(app);

    assert!(html.contains("disabled"), "html: {html}");
}

#[test]
fn input_renders_label_value_and_placeholder() {
    fn app() -> Element {
        rsx! {
            Input {
                label: "Title",
                value: "Hello",
                placeholder: "Type here",
                oninput: move |_| {},
            }
        }
    }

    let html = render(app);

    assert!(html.contains("Title"), "html: {html}");
    assert!(html.contains("Hello"), "html: {html}");
    assert!(html.contains("Type here"), "html: {html}");
}
