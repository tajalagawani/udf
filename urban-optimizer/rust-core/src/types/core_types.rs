//! Core Type Definitions
//!
//! Supports all 16 core types from core-types.json:
//! - Double-Loaded (6): 11-DL-1, 11-DL-2, 13-DL-1, 13-DL-2, 13-DL-3, 11-DL-ACC
//! - Single-Loaded (2): 11-SL-1, 13-SL-1
//! - Point-Access (3): 16-PT-1, 18-PT-1, 18-PT-2
//! - Gallery (1): 13-GA-1
//! - Skip-Stop (1): 13-SK-1
//! - Through-Unit: 2BR-TH configurations

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A building core type definition loaded from core-types.json
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoreTypeDefinition {
    /// Unique identifier (e.g., "13-DL-2", "18-PT-1")
    pub id: String,

    /// Human-readable name
    pub name: String,

    /// Core type category
    pub category: String,

    /// Circulation type: "double-loaded", "single-loaded", "point-access", "gallery", "skip-stop"
    #[serde(default)]
    pub circulation_type: String,

    /// Core dimensions
    pub dimensions: CoreDimensions,

    /// Staircase specifications
    #[serde(default)]
    pub staircases: Vec<StaircaseSpec>,

    /// Elevator specifications
    #[serde(default)]
    pub elevators: Vec<ElevatorSpec>,

    /// Corridor layout
    pub corridor: Option<CorridorSpec>,

    /// Unit slots available on this core
    #[serde(default)]
    pub unit_slots: Vec<UnitSlot>,

    /// Performance metrics
    pub metrics: Option<CoreMetrics>,

    /// Whether this is an accessible/ADA compliant core
    #[serde(default)]
    pub accessible: bool,

    /// Applicable floor ranges
    pub floor_range: Option<FloorRangeSpec>,

    /// Additional properties for extensibility
    #[serde(flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoreDimensions {
    /// Total width in meters
    pub width: f64,

    /// Total depth in meters
    pub depth: f64,

    /// Area in square meters
    #[serde(default)]
    pub area: f64,

    /// Number of structural spans
    #[serde(default)]
    pub spans: u32,

    /// Structural grid module (typically 6m)
    #[serde(default = "default_grid_module")]
    pub grid_module: f64,
}

fn default_grid_module() -> f64 {
    6.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StaircaseSpec {
    /// Staircase ID
    pub id: String,

    /// Type: "scissor", "straight", "return", "spiral"
    #[serde(rename = "type")]
    pub stair_type: String,

    /// Width in meters
    pub width: f64,

    /// Position within core
    pub position: CorePosition,

    /// Fire rating
    #[serde(default)]
    pub fire_rating: String,

    /// Whether pressurized
    #[serde(default)]
    pub pressurized: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ElevatorSpec {
    /// Elevator ID
    pub id: String,

    /// Type: "passenger", "freight", "service", "fire"
    #[serde(rename = "type")]
    pub elevator_type: String,

    /// Capacity in kg
    #[serde(default)]
    pub capacity: u32,

    /// Speed in m/s
    #[serde(default)]
    pub speed: f64,

    /// Shaft dimensions
    pub shaft_size: Option<ShaftSize>,

    /// Position within core
    pub position: CorePosition,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShaftSize {
    pub width: f64,
    pub depth: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CorridorSpec {
    /// Corridor type: "central", "side", "gallery", "none"
    #[serde(rename = "type")]
    pub corridor_type: String,

    /// Width in meters
    pub width: f64,

    /// Length in meters
    #[serde(default)]
    pub length: f64,

    /// Natural lighting
    #[serde(default)]
    pub natural_light: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorePosition {
    pub x: f64,
    pub y: f64,
    #[serde(default)]
    pub z: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnitSlot {
    /// Slot ID
    pub id: String,

    /// Position relative to core
    pub position: CorePosition,

    /// Orientation angle in degrees
    #[serde(default)]
    pub orientation: f64,

    /// Compatible unit types
    #[serde(default)]
    pub compatible_types: Vec<String>,

    /// Slot width available
    #[serde(default)]
    pub width: f64,

    /// Slot depth available
    #[serde(default)]
    pub depth: f64,

    /// Whether this is a corner slot
    #[serde(default)]
    pub corner: bool,

    /// View direction
    #[serde(default)]
    pub view_direction: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoreMetrics {
    /// Gross area of the core
    #[serde(default)]
    pub gross_area: f64,

    /// Net area (excluding structure)
    #[serde(default)]
    pub net_area: f64,

    /// Circulation area
    #[serde(default)]
    pub circulation_area: f64,

    /// Efficiency ratio
    #[serde(default)]
    pub efficiency: f64,

    /// Maximum travel distance to any unit
    #[serde(default)]
    pub max_travel_distance: f64,

    /// Units per core per floor
    #[serde(default)]
    pub units_per_floor: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FloorRangeSpec {
    pub min: u32,
    pub max: u32,
    #[serde(default)]
    pub typical: u32,
}

impl CoreTypeDefinition {
    /// Get the core module width (typically 18m = 3 spans)
    pub fn module_width(&self) -> f64 {
        self.dimensions.width
    }

    /// Get circulation type from ID pattern
    pub fn get_circulation_type(&self) -> &str {
        if self.id.contains("-DL-") {
            "double-loaded"
        } else if self.id.contains("-SL-") {
            "single-loaded"
        } else if self.id.contains("-PT-") {
            "point-access"
        } else if self.id.contains("-GA-") {
            "gallery"
        } else if self.id.contains("-SK-") {
            "skip-stop"
        } else {
            &self.circulation_type
        }
    }

    /// Get the depth prefix from ID (e.g., 11, 13, 16, 18)
    pub fn get_depth_prefix(&self) -> u32 {
        self.id
            .split('-')
            .next()
            .and_then(|s| s.parse().ok())
            .unwrap_or(13)
    }

    /// Check if this core is suitable for a given building depth
    pub fn is_suitable_for_depth(&self, building_depth: f64) -> bool {
        let prefix = self.get_depth_prefix() as f64;
        (building_depth - prefix).abs() < 2.0
    }

    /// Get number of unit slots per side
    pub fn slots_per_side(&self) -> (u32, u32) {
        let mut left = 0;
        let mut right = 0;

        for slot in &self.unit_slots {
            if slot.position.y < 0.0 {
                left += 1;
            } else {
                right += 1;
            }
        }

        (left, right)
    }
}

/// Core type category enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CoreCategory {
    #[serde(rename = "double-loaded")]
    DoubleLoaded,
    #[serde(rename = "single-loaded")]
    SingleLoaded,
    #[serde(rename = "point-access")]
    PointAccess,
    #[serde(rename = "gallery")]
    Gallery,
    #[serde(rename = "skip-stop")]
    SkipStop,
}

impl CoreCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::DoubleLoaded => "double-loaded",
            Self::SingleLoaded => "single-loaded",
            Self::PointAccess => "point-access",
            Self::Gallery => "gallery",
            Self::SkipStop => "skip-stop",
        }
    }
}

impl std::fmt::Display for CoreCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
