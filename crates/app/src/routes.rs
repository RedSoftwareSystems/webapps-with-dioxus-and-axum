use dioxus::prelude::*;

use crate::layout::Layout;
use crate::pages::home::Home;
use crate::pages::ticket_detail::TicketDetail;
use crate::pages::tickets::Tickets;

#[derive(Debug, Clone, PartialEq, Routable)]
pub enum Route {
    #[layout(Layout)]
    #[route("/")]
    Home {},
    #[route("/tickets")]
    Tickets {},
    #[route("/tickets/:id")]
    TicketDetail { id: String },
}
