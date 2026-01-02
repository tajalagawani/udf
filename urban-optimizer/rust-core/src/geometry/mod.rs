//! Geometry Module
//!
//! Provides geometry operations for urban optimization:
//! - Polygon calculations (area, perimeter, centroid)
//! - Point operations
//! - Edge analysis
//! - Setback calculations
//! - Building footprint generation

mod polygon;
mod point;
mod operations;
mod transform;

pub use polygon::*;
pub use point::*;
pub use operations::*;
pub use transform::*;
