//! Domain logic for Exploratory World.
//!
//! GTK and other UI dependencies must not be added to this crate.

pub mod geography;

pub use geography::{country_at, load_countries, Country};

/// Version of the current workspace package.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
