use demo_ui::{Button, Card, Input};
use dioxus::prelude::*;
use shared_types::{ApiErrorCode, NewTicket};

use crate::api_error::api_error;
use crate::routes::Route;
use crate::server::tickets::{create_ticket, list_tickets};

#[component]
pub fn Tickets() -> Element {
    let mut tickets = use_server_future(list_tickets)?;
    let mut title = use_signal(String::new);
    let mut body = use_signal(String::new);
    let mut form_error = use_signal(|| Option::<String>::None);

    let unauthorized = matches!(
        &*tickets.read(),
        Some(Err(error)) if api_error(error).code == ApiErrorCode::Unauthorized
    );

    if unauthorized {
        return rsx! {
            Card { title: "Tickets",
                p { "Accedi per vedere i ticket." }
                a { class: "btn btn-primary", href: "/auth/login", "Accedi" }
            }
        };
    }

    let tickets_state = tickets.read();

    rsx! {
        Card { title: "Tickets",
            Input {
                label: "Titolo",
                value: title(),
                placeholder: "Cosa c'è da fare?",
                oninput: move |value| title.set(value),
            }
            Input {
                label: "Dettagli",
                value: body(),
                oninput: move |value| body.set(value),
            }
            Button {
                label: "Crea",
                onclick: move |_| async move {
                    let input = NewTicket {
                        title: title(),
                        body: body(),
                    };

                    match create_ticket(input).await {
                        Ok(_) => {
                            title.set(String::new());
                            body.set(String::new());
                            form_error.set(None);
                            tickets.restart();
                        }
                        Err(error) => form_error.set(Some(api_error(&error).message)),
                    }
                },
            }
            if let Some(message) = form_error() {
                p { class: "error", "{message}" }
            }
            {match &*tickets_state {
                Some(Ok(list)) if list.is_empty() => rsx! {
                    p { "Nessun ticket." }
                },
                Some(Ok(list)) => rsx! {
                    ul { class: "ticket-list",
                        for ticket in list {
                            li { key: "{ticket.id}",
                                Link {
                                    to: Route::TicketDetail { id: ticket.id.to_string() },
                                    "{ticket.title}"
                                }
                            }
                        }
                    }
                },
                Some(Err(error)) => rsx! {
                    p { class: "error", "{api_error(error).message}" }
                },
                None => rsx! {
                    p { "Caricamento..." }
                },
            }}
        }
    }
}
