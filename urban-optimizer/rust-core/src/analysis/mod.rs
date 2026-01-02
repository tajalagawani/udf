//! Analysis Module
//!
//! Site and parcel analysis including:
//! - Parcel typology detection (I, II, L, U, O)
//! - Buildable zone calculation
//! - Edge classification
//! - Metrics calculation

mod site_analyzer;
mod typology;
mod metrics;

pub use site_analyzer::*;
pub use typology::*;
pub use metrics::*;
