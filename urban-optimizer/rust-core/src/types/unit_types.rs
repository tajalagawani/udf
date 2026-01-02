//! Unit Type Definitions
//!
//! Supports all unit types from unit-types.json:
//! - Studios: STUDIO-A, STUDIO-B, STUDIO-C
//! - 1BR: 1BR-A, 1BR-B, 1BR-C, 1BR-ACC
//! - 2BR: 2BR-A, 2BR-B, 2BR-C, 2BR-TH (through-unit)
//! - 3BR: 3BR-A, 3BR-B
//! - 4BR: 4BR-A
//! - Penthouse: PH-A, PH-DUPLEX
//! - Commercial: RETAIL-A, RETAIL-B
//! - Amenities: AMENITY-GYM, AMENITY-LOUNGE, AMENITY-COWORK

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A unit type definition loaded from unit-types.json
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnitTypeDefinition {
    /// Unique identifier (e.g., "2BR-A", "STUDIO-B")
    pub id: String,

    /// Human-readable name
    pub name: String,

    /// Category: "residential", "commercial", "amenity"
    #[serde(default = "default_residential")]
    pub category: String,

    /// Number of bedrooms (0 for studio, -1 for non-residential)
    #[serde(default)]
    pub bedrooms: u32,

    /// Number of bathrooms
    #[serde(default)]
    pub bathrooms: f64,

    /// Unit dimensions
    pub dimensions: UnitDimensions,

    /// Room layout
    #[serde(default)]
    pub rooms: Vec<RoomSpec>,

    /// Fixture schedules
    pub fixtures: Option<FixtureSchedule>,

    /// Finish specifications (by tier)
    pub finishes: Option<FinishSpec>,

    /// Accessibility features
    #[serde(default)]
    pub accessibility: AccessibilityFeatures,

    /// Economic data
    pub economics: Option<UnitEconomics>,

    /// Target occupancy
    #[serde(default)]
    pub target_occupancy: u32,

    /// Whether this is a through-unit (windows on both sides)
    #[serde(default)]
    pub through_unit: bool,

    /// Tier/quality level: "A", "B", "C"
    pub tier: Option<String>,

    /// Additional properties for extensibility
    #[serde(flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

fn default_residential() -> String {
    "residential".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnitDimensions {
    /// Net floor area in sqm
    pub nfa: f64,

    /// Gross floor area in sqm
    #[serde(default)]
    pub gfa: f64,

    /// Unit width (facade dimension)
    #[serde(default)]
    pub width: f64,

    /// Unit depth
    #[serde(default)]
    pub depth: f64,

    /// Floor-to-floor height
    #[serde(default = "default_floor_height")]
    pub floor_height: f64,

    /// Ceiling height
    #[serde(default = "default_ceiling_height")]
    pub ceiling_height: f64,

    /// Balcony area (if any)
    #[serde(default)]
    pub balcony_area: f64,
}

fn default_floor_height() -> f64 {
    3.0
}

fn default_ceiling_height() -> f64 {
    2.7
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoomSpec {
    /// Room ID
    pub id: String,

    /// Room name
    pub name: String,

    /// Room type: "bedroom", "living", "kitchen", "bathroom", "storage", etc.
    #[serde(rename = "type")]
    pub room_type: String,

    /// Room area in sqm
    #[serde(default)]
    pub area: f64,

    /// Room dimensions
    #[serde(default)]
    pub width: f64,
    #[serde(default)]
    pub depth: f64,

    /// Position within unit
    pub position: Option<RoomPosition>,

    /// Whether has window/natural light
    #[serde(default)]
    pub natural_light: bool,

    /// Required fixtures in this room
    #[serde(default)]
    pub required_fixtures: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomPosition {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FixtureSchedule {
    /// Kitchen fixtures
    #[serde(default)]
    pub kitchen: Vec<FixtureItem>,

    /// Bathroom fixtures
    #[serde(default)]
    pub bathroom: Vec<FixtureItem>,

    /// Mechanical fixtures
    #[serde(default)]
    pub mechanical: Vec<FixtureItem>,

    /// Other fixtures
    #[serde(default)]
    pub other: Vec<FixtureItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FixtureItem {
    /// Fixture name
    pub name: String,

    /// Quantity
    #[serde(default = "default_qty")]
    pub quantity: u32,

    /// Make/model (if specified)
    pub model: Option<String>,

    /// Cost estimate
    #[serde(default)]
    pub cost: f64,
}

fn default_qty() -> u32 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FinishSpec {
    /// Tier identifier
    pub tier: String,

    /// Floor finishes
    #[serde(default)]
    pub floors: HashMap<String, String>,

    /// Wall finishes
    #[serde(default)]
    pub walls: HashMap<String, String>,

    /// Ceiling finishes
    #[serde(default)]
    pub ceilings: HashMap<String, String>,

    /// Total finish cost per sqm
    #[serde(default)]
    pub cost_per_sqm: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AccessibilityFeatures {
    /// ADA/accessibility compliant
    #[serde(default)]
    pub ada_compliant: bool,

    /// Wheelchair accessible
    #[serde(default)]
    pub wheelchair_accessible: bool,

    /// Wider doorways
    #[serde(default)]
    pub wide_doorways: bool,

    /// Roll-in shower
    #[serde(default)]
    pub roll_in_shower: bool,

    /// Lowered counters
    #[serde(default)]
    pub lowered_counters: bool,

    /// Grab bars
    #[serde(default)]
    pub grab_bars: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnitEconomics {
    /// Construction cost per sqm
    #[serde(default)]
    pub construction_cost_per_sqm: f64,

    /// Total construction cost
    #[serde(default)]
    pub total_construction_cost: f64,

    /// Expected rental rate per month
    #[serde(default)]
    pub rental_rate: f64,

    /// Expected sale price
    #[serde(default)]
    pub sale_price: f64,

    /// Sale price per sqm
    #[serde(default)]
    pub price_per_sqm: f64,

    /// Market tier: "affordable", "market", "premium", "luxury"
    pub market_tier: Option<String>,
}

impl UnitTypeDefinition {
    /// Get unit category from ID pattern
    pub fn get_category_from_id(&self) -> &str {
        if self.id.starts_with("STUDIO") ||
           self.id.contains("BR") ||
           self.id.starts_with("PH") {
            "residential"
        } else if self.id.starts_with("RETAIL") ||
                  self.id.starts_with("OFFICE") ||
                  self.id.starts_with("COMMERCIAL") {
            "commercial"
        } else if self.id.starts_with("AMENITY") {
            "amenity"
        } else {
            &self.category
        }
    }

    /// Get bedroom count from ID pattern
    pub fn get_bedrooms_from_id(&self) -> u32 {
        if self.id.contains("STUDIO") {
            0
        } else if self.id.contains("1BR") {
            1
        } else if self.id.contains("2BR") {
            2
        } else if self.id.contains("3BR") {
            3
        } else if self.id.contains("4BR") {
            4
        } else if self.id.contains("PH") {
            3 // Penthouses typically 3+ BR
        } else {
            self.bedrooms
        }
    }

    /// Get tier from ID suffix
    pub fn get_tier_from_id(&self) -> &str {
        if self.id.ends_with("-A") || self.id.ends_with("-ACC") {
            "A"
        } else if self.id.ends_with("-B") {
            "B"
        } else if self.id.ends_with("-C") {
            "C"
        } else if self.id.contains("-TH") {
            "A" // Through-units are premium
        } else if self.id.contains("-DUPLEX") {
            "A" // Duplexes are premium
        } else {
            self.tier.as_deref().unwrap_or("B")
        }
    }

    /// Check if unit is suitable for a given slot width
    pub fn fits_slot(&self, slot_width: f64, slot_depth: f64) -> bool {
        self.dimensions.width <= slot_width && self.dimensions.depth <= slot_depth
    }

    /// Get efficiency ratio (NFA/GFA)
    pub fn efficiency(&self) -> f64 {
        if self.dimensions.gfa > 0.0 {
            self.dimensions.nfa / self.dimensions.gfa
        } else {
            0.85 // Default assumption
        }
    }

    /// Calculate monthly revenue
    pub fn monthly_revenue(&self) -> f64 {
        self.economics.as_ref()
            .map(|e| e.rental_rate)
            .unwrap_or(0.0)
    }

    /// Calculate construction cost
    pub fn construction_cost(&self) -> f64 {
        self.economics.as_ref()
            .map(|e| {
                if e.total_construction_cost > 0.0 {
                    e.total_construction_cost
                } else {
                    e.construction_cost_per_sqm * self.dimensions.gfa
                }
            })
            .unwrap_or(0.0)
    }
}

/// Unit category enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UnitCategory {
    Residential,
    Commercial,
    Amenity,
    Parking,
    Mechanical,
}

impl UnitCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Residential => "residential",
            Self::Commercial => "commercial",
            Self::Amenity => "amenity",
            Self::Parking => "parking",
            Self::Mechanical => "mechanical",
        }
    }
}

/// Unit size classification
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UnitSize {
    Studio,
    OneBed,
    TwoBed,
    ThreeBed,
    FourBed,
    Penthouse,
}

impl UnitSize {
    pub fn from_bedrooms(bedrooms: u32) -> Self {
        match bedrooms {
            0 => Self::Studio,
            1 => Self::OneBed,
            2 => Self::TwoBed,
            3 => Self::ThreeBed,
            _ => Self::FourBed,
        }
    }

    pub fn bedrooms(&self) -> u32 {
        match self {
            Self::Studio => 0,
            Self::OneBed => 1,
            Self::TwoBed => 2,
            Self::ThreeBed => 3,
            Self::FourBed => 4,
            Self::Penthouse => 3,
        }
    }
}
