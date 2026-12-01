use demo_ui::{Button, Card, ConfirmDialog, Input};
use dioxus::prelude::*;
use shared_types::{ApiErrorCode, NewTicket, Ticket};

use crate::api_error::api_error;
use crate::routes::Route;
use crate::server::tickets::{create_ticket, delete_ticket, list_tickets};

#[component]
pub fn Tickets() -> Element {
    let mut tickets = use_server_future(list_tickets)?;
    let mut title = use_signal(String::new);
    let mut form_error = use_signal(|| Option::<String>::None);
    let mut pending_delete = use_signal(|| Option::<Ticket>::None);
    let mut delete_error = use_signal(|| Option::<String>::None);

    let unauthorized = matches!(
        &*tickets.read(),
        Some(Err(error)) if api_error(error).code == ApiErrorCode::Unauthorized
    );

    if unauthorized {
        return rsx! {
            Card { title: "Tickets",
                p { "Sign in to see the tickets." }
                a { class: "btn btn-primary", href: "/auth/login", "Sign in" }
            }
        };
    }

    let tickets_state = tickets.read();

    rsx! {
        Card { title: "Tickets",
            Input {
                label: "Title",
                value: title(),
                placeholder: "What needs to be done?",
                oninput: move |value| title.set(value),
            }
            Button {
                label: "Create",
                onclick: move |_| async move {
                    let input = NewTicket {
                        title: title(),
                        body: String::new(),
                    };

                    match create_ticket(input).await {
                        Ok(_) => {
                            title.set(String::new());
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
                    p { "No tickets." }
                },
                Some(Ok(list)) => rsx! {
                    ul { class: "ticket-list",
                        for ticket in list {
                            li { key: "{ticket.id}", class: "ticket-row",
                                span { class: "ticket-main",
                                    Link {
                                        to: Route::TicketDetail { id: ticket.id.to_string() },
                                        "{ticket.title}"
                                    }
                                    if ticket.done {
                                        span { class: "done-mark", title: "Done", "✓" }
                                    }
                                }
                                button {
                                    class: "icon-btn",
                                    r#type: "button",
                                    "aria-label": "Delete ticket",
                                    onclick: {
                                        let ticket = ticket.clone();
                                        move |_| {
                                            delete_error.set(None);
                                            pending_delete.set(Some(ticket.clone()));
                                        }
                                    },
                                    "♻"
                                }
                            }
                        }
                    }
                },
                Some(Err(error)) => rsx! {
                    p { class: "error", "{api_error(error).message}" }
                },
                None => rsx! {
                    p { "Loading..." }
                },
            }}
        }
        if let Some(ticket) = pending_delete() {
            ConfirmDialog {
                title: "Delete ticket",
                message: format!("Delete \"{}\"? This cannot be undone.", ticket.title),
                confirm_label: "Delete",
                cancel_label: "Cancel",
                error: delete_error(),
                onconfirm: move |_| async move {
                    match delete_ticket(ticket.id).await {
                        Ok(()) => {
                            pending_delete.set(None);
                            delete_error.set(None);
                            tickets.restart();
                        }
                        Err(error) => delete_error.set(Some(api_error(&error).message)),
                    }
                },
                oncancel: move |_| {
                    pending_delete.set(None);
                    delete_error.set(None);
                },
            }
        }
    }
}
