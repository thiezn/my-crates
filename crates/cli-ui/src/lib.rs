#![doc = include_str!("../README.md")]

mod error;
pub mod markdown;
#[cfg(feature = "output")]
pub mod output;
mod ui;

pub use error::{Error, Result};
pub use ui::UI;
