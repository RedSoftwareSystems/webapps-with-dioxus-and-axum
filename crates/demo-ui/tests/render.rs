use demo_ui::{Button, ButtonVariant, Card, Input};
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
