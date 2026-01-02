//! Parcel Type Definitions
//!
//! Implements the parcel typology system from TYPOLOGY-SYSTEM.md:
//! - Type I: Single built side
//! - Type II: Two parallel built sides
//! - Type L: Two adjacent sides (corner)
//! - Type U: Three sides
//! - Type O: Full perimeter
//! - Type LI: Irregular

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Parcel typology classification
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ParcelTypology {
    /// Single built side - simple slab or point buildings
    #[serde(rename = "I")]
    TypeI,

    /// Two parallel built sides - twin slabs
    #[serde(rename = "II")]
    TypeII,

    /// Two adjacent sides (corner lot) - L-shaped buildings
    #[serde(rename = "L")]
    TypeL,

    /// Three built sides - U-shaped buildings
    #[serde(rename = "U")]
    TypeU,

    /// Full perimeter - courtyard/O-shaped buildings
    #[serde(rename = "O")]
    TypeO,

    /// Irregular parcel shape
    #[serde(rename = "LI")]
    Irregular,
}

impl ParcelTypology {
    /// Get string representation
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::TypeI => "I",
            Self::TypeII => "II",
            Self::TypeL => "L",
            Self::TypeU => "U",
            Self::TypeO => "O",
            Self::Irregular => "LI",
        }
    }

    /// Get human-readable description
    pub fn description(&self) -> &'static str {
        match self {
            Self::TypeI => "Single side access - suitable for slab or point buildings",
            Self::TypeII => "Parallel side access - suitable for twin slabs",
            Self::TypeL => "Corner access - suitable for L-shaped buildings",
            Self::TypeU => "Three-side access - suitable for U-shaped buildings",
            Self::TypeO => "Full perimeter access - suitable for courtyard buildings",
            Self::Irregular => "Irregular shape - requires custom configuration",
        }
    }

    /// Get compatible building typologies
    pub fn compatible_building_types(&self) -> Vec<BuildingTypology> {
        match self {
            Self::TypeI => vec![BuildingTypology::Point, BuildingTypology::Slab],
            Self::TypeII => vec![BuildingTypology::Slab, BuildingTypology::Point],
            Self::TypeL => vec![BuildingTypology::L, BuildingTypology::Slab, BuildingTypology::Point],
            Self::TypeU => vec![BuildingTypology::U, BuildingTypology::L, BuildingTypology::Slab],
            Self::TypeO => vec![BuildingTypology::O, BuildingTypology::U, BuildingTypology::L],
            Self::Irregular => vec![BuildingTypology::Point, BuildingTypology::Slab],
        }
    }

    /// Get minimum number of street-facing sides
    pub fn min_street_sides(&self) -> u32 {
        match self {
            Self::TypeI => 1,
            Self::TypeII => 2,
            Self::TypeL => 2,
            Self::TypeU => 3,
            Self::TypeO => 4,
            Self::Irregular => 1,
        }
    }

    /// Parse from string
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_uppercase().as_str() {
            "I" | "1" | "TYPE-I" | "TYPEI" => Some(Self::TypeI),
            "II" | "2" | "TYPE-II" | "TYPEII" => Some(Self::TypeII),
            "L" | "TYPE-L" | "TYPEL" => Some(Self::TypeL),
            "U" | "TYPE-U" | "TYPEU" => Some(Self::TypeU),
            "O" | "0" | "TYPE-O" | "TYPEO" => Some(Self::TypeO),
            "LI" | "IRREGULAR" | "TYPE-LI" => Some(Self::Irregular),
            _ => None,
        }
    }
}

impl std::fmt::Display for ParcelTypology {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Building typology classification
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BuildingTypology {
    /// Point tower - central core with surrounding units
    Point,

    /// Linear slab - elongated building with corridor
    Slab,

    /// L-shaped - two connected wings at 90°
    L,

    /// U-shaped - three wings enclosing courtyard
    U,

    /// O-shaped - full perimeter courtyard building
    O,
}

impl BuildingTypology {
    /// Get string representation
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Point => "Point",
            Self::Slab => "Slab",
            Self::L => "L",
            Self::U => "U",
            Self::O => "O",
        }
    }

    /// Get typical core arrangement
    pub fn core_arrangement(&self) -> &'static str {
        match self {
            Self::Point => "central",
            Self::Slab => "linear",
            Self::L => "corner-plus-linear",
            Self::U => "corner-plus-linear",
            Self::O => "corner-plus-linear",
        }
    }

    /// Get number of wings/segments
    pub fn wing_count(&self) -> u32 {
        match self {
            Self::Point => 0,
            Self::Slab => 1,
            Self::L => 2,
            Self::U => 3,
            Self::O => 4,
        }
    }

    /// Get typical efficiency range (NFA/GFA)
    pub fn efficiency_range(&self) -> (f64, f64) {
        match self {
            Self::Point => (0.70, 0.78),
            Self::Slab => (0.80, 0.88),
            Self::L => (0.78, 0.85),
            Self::U => (0.75, 0.83),
            Self::O => (0.72, 0.80),
        }
    }

    /// Check if this building type fits in a parcel
    pub fn fits_parcel(&self, parcel: ParcelTypology) -> bool {
        parcel.compatible_building_types().contains(self)
    }

    /// Parse from string
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_uppercase().as_str() {
            "POINT" | "TOWER" | "PT" => Some(Self::Point),
            "SLAB" | "BAR" | "LINEAR" => Some(Self::Slab),
            "L" | "L-SHAPE" | "LSHAPE" | "ELL" => Some(Self::L),
            "U" | "U-SHAPE" | "USHAPE" => Some(Self::U),
            "O" | "O-SHAPE" | "OSHAPE" | "COURTYARD" | "PERIMETER" => Some(Self::O),
            _ => None,
        }
    }
}

impl std::fmt::Display for BuildingTypology {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Building variant within a typology
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildingVariant {
    /// Variant name
    pub name: String,

    /// Base typology
    pub typology: BuildingTypology,

    /// Wing spans (number of structural modules per wing)
    pub spans: Vec<u32>,

    /// Building depth in meters
    pub depth: f64,

    /// Whether bent/articulated
    #[serde(default)]
    pub bent: bool,

    /// Rotation angle
    #[serde(default)]
    pub rotation: f64,

    /// Whether mirrored
    #[serde(default)]
    pub mirrored: bool,
}

impl BuildingVariant {
    /// Create a new variant
    pub fn new(typology: BuildingTypology, spans: Vec<u32>, depth: f64) -> Self {
        Self {
            name: format!("{}-{}", typology.as_str(), spans.iter().map(|s| s.to_string()).collect::<Vec<_>>().join("-")),
            typology,
            spans,
            depth,
            bent: false,
            rotation: 0.0,
            mirrored: false,
        }
    }

    /// Calculate total span count
    pub fn total_spans(&self) -> u32 {
        self.spans.iter().sum()
    }

    /// Calculate footprint area (approximate)
    pub fn footprint_area(&self, span_length: f64) -> f64 {
        let total_length = self.total_spans() as f64 * span_length;
        match self.typology {
            BuildingTypology::Point => self.depth * self.depth,
            BuildingTypology::Slab => total_length * self.depth,
            BuildingTypology::L => {
                // L-shape: two wings
                let wing1 = self.spans.get(0).copied().unwrap_or(0) as f64 * span_length * self.depth;
                let wing2 = self.spans.get(1).copied().unwrap_or(0) as f64 * span_length * self.depth;
                wing1 + wing2 - (self.depth * self.depth) // Subtract corner overlap
            }
            BuildingTypology::U => {
                // U-shape: three wings
                let wing1 = self.spans.get(0).copied().unwrap_or(0) as f64 * span_length * self.depth;
                let wing2 = self.spans.get(1).copied().unwrap_or(0) as f64 * span_length * self.depth;
                let wing3 = self.spans.get(2).copied().unwrap_or(0) as f64 * span_length * self.depth;
                wing1 + wing2 + wing3 - 2.0 * (self.depth * self.depth)
            }
            BuildingTypology::O => {
                // O-shape: four wings
                let total = total_length * self.depth;
                total - 4.0 * (self.depth * self.depth) + 4.0 * (self.depth * self.depth) // Simplified
            }
        }
    }

    /// Create rotated version
    pub fn rotate(&self, angle: f64) -> Self {
        Self {
            rotation: (self.rotation + angle) % 360.0,
            ..self.clone()
        }
    }

    /// Create mirrored version
    pub fn mirror(&self) -> Self {
        Self {
            mirrored: !self.mirrored,
            ..self.clone()
        }
    }
}

/// Edge classification for parcel analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParcelEdge {
    /// Edge index
    pub index: u32,

    /// Start point
    pub start: [f64; 2],

    /// End point
    pub end: [f64; 2],

    /// Edge length in meters
    pub length: f64,

    /// Edge angle in degrees (from north)
    pub angle: f64,

    /// Edge type
    pub edge_type: EdgeType,

    /// Street information if applicable
    pub street: Option<StreetInfo>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EdgeType {
    Street,
    Property,
    Alley,
    Easement,
    Water,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreetInfo {
    pub name: Option<String>,
    pub street_type: String,
    pub width: f64,
    pub sidewalk_width: Option<f64>,
}

impl ParcelEdge {
    /// Calculate edge length from points
    pub fn calculate_length(start: [f64; 2], end: [f64; 2]) -> f64 {
        let dx = end[0] - start[0];
        let dy = end[1] - start[1];
        (dx * dx + dy * dy).sqrt()
    }

    /// Calculate edge angle from north (clockwise)
    pub fn calculate_angle(start: [f64; 2], end: [f64; 2]) -> f64 {
        let dx = end[0] - start[0];
        let dy = end[1] - start[1];
        let angle_rad = dy.atan2(dx);
        let angle_deg = angle_rad.to_degrees();
        // Convert to bearing from north
        (90.0 - angle_deg + 360.0) % 360.0
    }

    /// Check if this edge is roughly parallel to another
    pub fn is_parallel_to(&self, other: &ParcelEdge, tolerance: f64) -> bool {
        let angle_diff = (self.angle - other.angle).abs();
        let normalized = if angle_diff > 180.0 { 360.0 - angle_diff } else { angle_diff };
        normalized < tolerance || (180.0 - normalized).abs() < tolerance
    }

    /// Check if this edge is perpendicular to another
    pub fn is_perpendicular_to(&self, other: &ParcelEdge, tolerance: f64) -> bool {
        let angle_diff = (self.angle - other.angle).abs();
        let normalized = if angle_diff > 180.0 { 360.0 - angle_diff } else { angle_diff };
        (90.0 - normalized).abs() < tolerance || (normalized - 90.0).abs() < tolerance
    }
}

/// Parcel configuration result
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParcelConfiguration {
    /// Parcel typology
    pub typology: ParcelTypology,

    /// Selected building typology
    pub building_typology: BuildingTypology,

    /// Building variant
    pub variant: BuildingVariant,

    /// Position within parcel
    pub position: [f64; 2],

    /// Optimization score
    pub score: f64,

    /// Calculated metrics
    pub metrics: ParcelConfigMetrics,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParcelConfigMetrics {
    /// Site Coverage Ratio
    pub scr: f64,

    /// Floor Area Ratio
    pub far: f64,

    /// Number of floors
    pub floors: u32,

    /// Open space area
    pub open_space: f64,

    /// Efficiency score
    pub efficiency: f64,

    /// Daylight access score (0-1)
    pub daylight: f64,

    /// View capture score (0-1)
    pub views: f64,
}
