//! Optimization Module
//!
//! Main optimization pipeline:
//! - Site analysis
//! - Template selection (NEW)
//! - Configuration generation (4000+)
//! - Evaluation
//! - Selection of best configurations
//! - UDF output generation

mod optimizer;
mod template_selector;

pub use optimizer::*;
pub use template_selector::*;
