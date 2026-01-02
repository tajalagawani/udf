//! Evaluation Module
//!
//! Evaluates building configurations for optimization:
//! - SCR, FAR calculations
//! - Efficiency scoring
//! - Daylight and view analysis
//! - Constraint checking

mod scorer;
mod constraints;

pub use scorer::*;
pub use constraints::*;
