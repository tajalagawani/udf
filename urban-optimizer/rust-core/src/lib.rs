//! Urban Development Optimization Engine
//!
//! A high-performance optimization engine for urban development planning.
//! Takes a polygon (parcel boundary) as input and generates optimized
//! building configurations following the UDF (Universal Data Format) schema.

#[cfg(feature = "console_error_panic_hook")]
pub use console_error_panic_hook::set_once as set_panic_hook;

pub mod types;
pub mod geometry;
pub mod analysis;
pub mod generation;
pub mod evaluation;
pub mod optimization;
pub mod wasm;

pub use types::*;
pub use geometry::*;
pub use analysis::*;
pub use generation::*;
pub use evaluation::*;
pub use optimization::*;
