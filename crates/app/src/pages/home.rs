use dioxus::prelude::*;

use crate::routes::Route;

#[component]
pub fn Home() -> Element {
    rsx! {
        section { class: "home",
            img {
                class: "logo",
                src: asset!("/assets/logo.svg"),
                alt: "Demo Tickets",
                width: "96",
                height: "96",
            }
            h1 { class: "home-title", "Demo Tickets" }
            p { class: "home-lede",
                "Fullstack webapp in Rust: Axum on the server, Dioxus in the browser."
            }
            Link { class: "btn btn-primary", to: Route::Tickets {}, "Go to tickets" }
        }
    }
}
