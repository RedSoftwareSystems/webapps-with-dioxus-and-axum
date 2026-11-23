//! Presentational components for the demo.
//!
//! Props in, events out. No business logic, no data fetching, no routing.

mod button;
mod card;
mod input;

pub use button::{Button, ButtonVariant};
pub use card::Card;
pub use input::Input;
