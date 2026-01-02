//! Assembly Type Definitions
//!
//! Supports all assembly types from assemblies-library.json:
//! - Wall assemblies (interior, exterior, fire-rated)
//! - Floor assemblies
//! - Ceiling assemblies
//! - Roof assemblies
//! - Door and window assemblies with performance data

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// An assembly definition loaded from assemblies-library.json
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssemblyDefinition {
    /// Unique identifier
    pub id: String,

    /// Human-readable name
    pub name: String,

    /// Assembly category: "wall", "floor", "ceiling", "roof", "door", "window"
    pub category: String,

    /// Assembly type/variant
    #[serde(rename = "type")]
    #[serde(default)]
    pub assembly_type: String,

    /// Layer composition
    #[serde(default)]
    pub layers: Vec<AssemblyLayer>,

    /// Total thickness in mm
    #[serde(default)]
    pub total_thickness: f64,

    /// Performance metrics
    pub performance: Option<AssemblyPerformance>,

    /// Fire rating
    pub fire_rating: Option<FireRatingSpec>,

    /// Applicable use cases
    #[serde(default)]
    pub applications: Vec<String>,

    /// Cost information
    pub cost: Option<AssemblyCost>,

    /// Installation specifications
    pub installation: Option<InstallationSpec>,

    /// Code compliance
    #[serde(default)]
    pub code_compliance: Vec<String>,

    /// Additional properties for extensibility
    #[serde(flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssemblyLayer {
    /// Layer position (from exterior to interior)
    #[serde(default)]
    pub position: u32,

    /// Layer name
    pub name: String,

    /// Material ID reference
    #[serde(default)]
    pub material_id: String,

    /// Material name (if not using ID)
    #[serde(default)]
    pub material: String,

    /// Thickness in mm
    #[serde(default)]
    pub thickness: f64,

    /// Function: "structure", "insulation", "vapor-barrier", "finish", etc.
    #[serde(default)]
    pub function: String,

    /// Whether continuous
    #[serde(default)]
    pub continuous: bool,

    /// R-value contribution
    #[serde(default)]
    pub r_value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssemblyPerformance {
    /// Total R-value
    #[serde(default)]
    pub r_value: f64,

    /// U-value
    #[serde(default)]
    pub u_value: f64,

    /// STC rating (Sound Transmission Class)
    #[serde(default)]
    pub stc: u32,

    /// IIC rating (Impact Insulation Class)
    #[serde(default)]
    pub iic: u32,

    /// SHGC (Solar Heat Gain Coefficient) for glazing
    #[serde(default)]
    pub shgc: f64,

    /// VLT (Visible Light Transmittance) for glazing
    #[serde(default)]
    pub vlt: f64,

    /// Air leakage rate
    #[serde(default)]
    pub air_leakage: f64,

    /// Water resistance
    #[serde(default)]
    pub water_resistance: String,

    /// Weight per sqm
    #[serde(default)]
    pub weight_per_sqm: f64,

    /// Structural capacity
    pub structural: Option<StructuralCapacity>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StructuralCapacity {
    /// Load bearing capacity in kN/m
    #[serde(default)]
    pub load_bearing: f64,

    /// Deflection limit
    #[serde(default)]
    pub deflection_limit: String,

    /// Span capability in meters
    #[serde(default)]
    pub max_span: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FireRatingSpec {
    /// Fire rating (e.g., "1-hour", "2-hour")
    pub rating: String,

    /// Testing standard (e.g., "ASTM E119")
    #[serde(default)]
    pub standard: String,

    /// Whether rated from both sides
    #[serde(default)]
    pub both_sides: bool,

    /// Assembly mark/listing
    #[serde(default)]
    pub listing: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssemblyCost {
    /// Material cost per sqm
    #[serde(default)]
    pub material_cost: f64,

    /// Labor cost per sqm
    #[serde(default)]
    pub labor_cost: f64,

    /// Total installed cost per sqm
    #[serde(default)]
    pub installed_cost: f64,

    /// Currency
    #[serde(default = "default_currency")]
    pub currency: String,
}

fn default_currency() -> String {
    "USD".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallationSpec {
    /// Installation sequence
    #[serde(default)]
    pub sequence: Vec<String>,

    /// Required trades
    #[serde(default)]
    pub trades: Vec<String>,

    /// Installation time in hours per sqm
    #[serde(default)]
    pub time_per_sqm: f64,

    /// Special requirements
    #[serde(default)]
    pub requirements: Vec<String>,

    /// Quality control points
    #[serde(default)]
    pub qc_points: Vec<String>,
}

impl AssemblyDefinition {
    /// Check if assembly meets thermal requirements
    pub fn meets_thermal_requirement(&self, min_r_value: f64) -> bool {
        self.performance.as_ref()
            .map(|p| p.r_value >= min_r_value)
            .unwrap_or(false)
    }

    /// Check if assembly meets acoustic requirements
    pub fn meets_acoustic_requirement(&self, min_stc: u32) -> bool {
        self.performance.as_ref()
            .map(|p| p.stc >= min_stc)
            .unwrap_or(false)
    }

    /// Check if assembly meets fire rating requirement
    pub fn meets_fire_requirement(&self, required_rating: &str) -> bool {
        self.fire_rating.as_ref()
            .map(|f| Self::compare_fire_rating(&f.rating, required_rating))
            .unwrap_or(false)
    }

    /// Compare fire ratings (returns true if actual >= required)
    fn compare_fire_rating(actual: &str, required: &str) -> bool {
        let actual_hours = Self::parse_fire_hours(actual);
        let required_hours = Self::parse_fire_hours(required);
        actual_hours >= required_hours
    }

    fn parse_fire_hours(rating: &str) -> f64 {
        if rating.contains("3") {
            3.0
        } else if rating.contains("2") {
            2.0
        } else if rating.contains("1") {
            1.0
        } else if rating.contains("45") || rating.contains("0.75") {
            0.75
        } else if rating.contains("30") || rating.contains("0.5") {
            0.5
        } else {
            0.0
        }
    }

    /// Get total installed cost
    pub fn total_cost_per_sqm(&self) -> f64 {
        self.cost.as_ref()
            .map(|c| {
                if c.installed_cost > 0.0 {
                    c.installed_cost
                } else {
                    c.material_cost + c.labor_cost
                }
            })
            .unwrap_or(0.0)
    }

    /// Calculate total R-value from layers
    pub fn calculate_r_value(&self) -> f64 {
        self.layers.iter()
            .map(|layer| layer.r_value)
            .sum()
    }

    /// Get assembly weight per sqm
    pub fn weight_per_sqm(&self) -> f64 {
        self.performance.as_ref()
            .map(|p| p.weight_per_sqm)
            .unwrap_or(0.0)
    }

    /// Check if suitable for exterior application
    pub fn is_exterior(&self) -> bool {
        self.applications.iter().any(|app|
            app.contains("exterior") ||
            app.contains("facade") ||
            app.contains("weather")
        ) ||
        self.assembly_type.contains("exterior")
    }

    /// Check if rated for fire separation
    pub fn is_fire_rated(&self) -> bool {
        self.fire_rating.is_some()
    }
}

/// Assembly category enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AssemblyCategory {
    Wall,
    Floor,
    Ceiling,
    Roof,
    Door,
    Window,
    Partition,
    Curtainwall,
}

impl AssemblyCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Wall => "wall",
            Self::Floor => "floor",
            Self::Ceiling => "ceiling",
            Self::Roof => "roof",
            Self::Door => "door",
            Self::Window => "window",
            Self::Partition => "partition",
            Self::Curtainwall => "curtainwall",
        }
    }
}

/// Wall type enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WallType {
    #[serde(rename = "exterior")]
    Exterior,
    #[serde(rename = "interior")]
    Interior,
    #[serde(rename = "partition")]
    Partition,
    #[serde(rename = "demising")]
    Demising,
    #[serde(rename = "corridor")]
    Corridor,
    #[serde(rename = "shaft")]
    Shaft,
}

/// Door type enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DoorType {
    Entry,
    Interior,
    Closet,
    Fire,
    Exit,
    Overhead,
}

/// Window type enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WindowType {
    Fixed,
    Operable,
    Sliding,
    Casement,
    Awning,
    Storefront,
}
