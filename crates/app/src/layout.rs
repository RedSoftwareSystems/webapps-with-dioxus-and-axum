use dioxus::prelude::*;

use crate::auth::current_user;
use crate::routes::Route;

#[component]
pub fn Layout() -> Element {
    let user = use_server_future(current_user)?;
    let user = user.read();

    rsx! {
        header { class: "site-header",
            nav { class: "site-nav",
                Link { to: Route::Home {}, "Home" }
                Link { to: Route::Tickets {}, "Tickets" }
                {match &*user {
                    Some(Ok(Some(user))) => rsx! {
                        span { class: "site-user", "{user.email}" }
                        a { class: "btn btn-secondary", href: "/auth/logout", "Sign out" }
                    },
                    Some(Ok(None)) => rsx! {
                        a { class: "btn btn-primary", href: "/auth/login", "Sign in" }
                    },
                    Some(Err(error)) => rsx! {
                        span { class: "site-user", "{crate::api_error::api_error(error).message}" }
                    },
                    None => rsx! {
                        span { class: "site-user", "..." }
                    },
                }}
            }
        }
        main { class: "container",
            Outlet::<Route> {}
        }
    }
}
