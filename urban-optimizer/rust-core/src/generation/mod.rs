//! Generation Module
//!
//! Generates building configurations for optimization:
//! - 4000+ configuration generation per parcel
//! - Building footprint creation
//! - Core distribution
//! - Unit placement
//! - Parking calculations (NEW)

mod configuration;
mod building;
mod core;
mod unit;
mod parking;

pub use configuration::*;
pub use building::*;
pub use core::*;
pub use unit::*;
pub use parking::*;
