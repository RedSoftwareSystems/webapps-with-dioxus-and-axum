use demo_ui::Card;
use dioxus::prelude::*;

#[component]
pub fn TicketDetail(id: String) -> Element {
    rsx! {
        Card { title: "Ticket",
            p { "ID: {id}" }
        }
    }
}
