//! Presentational components for the demo.
//!
//! Props in, events out. No business logic, no data fetching, no routing.

mod button;
mod card;
mod confirm_dialog;
mod input;
mod modal;
mod switch;

pub use button::{Button, ButtonVariant};
pub use card::Card;
pub use confirm_dialog::ConfirmDialog;
pub use input::Input;
pub use modal::Modal;
pub use switch::Switch;
