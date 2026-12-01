use demo_ui::{Button, Card, Input, Switch};
use dioxus::prelude::*;
use shared_types::{Ticket, UpdateTicket};

use crate::api_error::api_error;
use crate::server::tickets::{get_ticket, update_ticket};

#[component]
pub fn TicketDetail(id: String) -> Element {
    let ticket = use_server_future(move || {
        let id = id.clone();
        async move { get_ticket(id).await }
    })?;

    let ticket_state = ticket.read();

    rsx! {
        Card { title: "Ticket",
            {match &*ticket_state {
                Some(Ok(ticket)) => rsx! {
                    TicketEditor { ticket: ticket.clone() }
                },
                Some(Err(error)) => rsx! {
                    p { class: "error", "{api_error(error).message}" }
                },
                None => rsx! {
                    p { "Loading..." }
                },
            }}
        }
    }
}

#[component]
fn TicketEditor(ticket: Ticket) -> Element {
    let initial_title = ticket.title.clone();
    let initial_body = ticket.body.clone();
    let initial_done = ticket.done;
    let ticket_id = ticket.id;

    let mut title = use_signal(move || initial_title);
    let mut body = use_signal(move || initial_body);
    let mut done = use_signal(move || initial_done);
    let mut error = use_signal(|| Option::<String>::None);
    let mut saved = use_signal(|| false);

    let fields_disabled = done();

    rsx! {
        Input {
            label: "Title",
            value: title(),
            disabled: fields_disabled,
            oninput: move |value| {
                saved.set(false);
                title.set(value);
            },
        }
        Input {
            label: "Details",
            value: body(),
            disabled: fields_disabled,
            oninput: move |value| {
                saved.set(false);
                body.set(value);
            },
        }
        Switch {
            label: "Done",
            checked: done(),
            onchange: move |value| {
                saved.set(false);
                done.set(value);
            },
        }
        Button {
            label: "Save",
            onclick: move |_| async move {
                let input = UpdateTicket {
                    title: title(),
                    body: body(),
                    done: done(),
                };

                match update_ticket(ticket_id.to_string(), input).await {
                    Ok(updated) => {
                        title.set(updated.title);
                        body.set(updated.body);
                        done.set(updated.done);
                        error.set(None);
                        saved.set(true);
                    }
                    Err(err) => {
                        saved.set(false);
                        error.set(Some(api_error(&err).message));
                    }
                }
            },
        }
        if let Some(message) = error() {
            p { class: "error", "{message}" }
        }
        if saved() {
            p { class: "success", "Saved." }
        }
    }
}
