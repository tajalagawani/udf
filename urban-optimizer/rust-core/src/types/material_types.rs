//! Material Type Definitions
//!
//! Supports all materials from materials-library.json including:
//! - Structural: Concrete, steel, timber
//! - Cladding: Glass, metal panels, masonry
//! - Insulation: Mineral wool, foam, aerogel
//! - Finishes: Paint, tile, wood, carpet

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A material definition loaded from materials-library.json
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaterialDefinition {
    /// Unique identifier
    pub id: String,

    /// Human-readable name
    pub name: String,

    /// Material category
    pub category: String,

    /// Subcategory
    #[serde(default)]
    pub subcategory: String,

    /// Physical properties
    pub properties: Option<MaterialProperties>,

    /// Thermal properties
    pub thermal: Option<ThermalProperties>,

    /// Acoustic properties
    pub acoustic: Option<AcousticProperties>,

    /// Fire properties
    pub fire: Option<FireProperties>,

    /// Environmental/sustainability data
    pub environmental: Option<EnvironmentalProperties>,

    /// Cost information
    pub cost: Option<MaterialCost>,

    /// Manufacturer data
    pub manufacturer: Option<ManufacturerInfo>,

    /// Applicable use cases
    #[serde(default)]
    pub applications: Vec<String>,

    /// Finish quality tier
    pub tier: Option<String>,

    /// Additional properties for extensibility
    #[serde(flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaterialProperties {
    /// Density in kg/m³
    #[serde(default)]
    pub density: f64,

    /// Compressive strength in MPa
    #[serde(default)]
    pub compressive_strength: f64,

    /// Tensile strength in MPa
    #[serde(default)]
    pub tensile_strength: f64,

    /// Elastic modulus in GPa
    #[serde(default)]
    pub elastic_modulus: f64,

    /// Typical thickness in mm
    #[serde(default)]
    pub thickness: f64,

    /// Weight per unit area in kg/m²
    #[serde(default)]
    pub weight_per_sqm: f64,

    /// Color options
    #[serde(default)]
    pub colors: Vec<String>,

    /// Available sizes
    #[serde(default)]
    pub sizes: Vec<MaterialSize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaterialSize {
    pub width: f64,
    pub height: f64,
    #[serde(default)]
    pub thickness: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThermalProperties {
    /// R-value (thermal resistance) in m²·K/W
    #[serde(default)]
    pub r_value: f64,

    /// U-value (thermal transmittance) in W/(m²·K)
    #[serde(default)]
    pub u_value: f64,

    /// Thermal conductivity in W/(m·K)
    #[serde(default)]
    pub conductivity: f64,

    /// Specific heat capacity in J/(kg·K)
    #[serde(default)]
    pub specific_heat: f64,

    /// Thermal mass in kJ/(m²·K)
    #[serde(default)]
    pub thermal_mass: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AcousticProperties {
    /// Sound Transmission Class (STC rating)
    #[serde(default)]
    pub stc: u32,

    /// Impact Insulation Class (IIC rating)
    #[serde(default)]
    pub iic: u32,

    /// Noise Reduction Coefficient (0-1)
    #[serde(default)]
    pub nrc: f64,

    /// Sound absorption coefficient
    #[serde(default)]
    pub absorption: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FireProperties {
    /// Fire rating (e.g., "1-hour", "2-hour")
    #[serde(default)]
    pub rating: String,

    /// Fire class (A, B, C, etc.)
    #[serde(default)]
    pub class: String,

    /// Flame spread index
    #[serde(default)]
    pub flame_spread: u32,

    /// Smoke development index
    #[serde(default)]
    pub smoke_development: u32,

    /// Whether non-combustible
    #[serde(default)]
    pub non_combustible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentalProperties {
    /// Embodied carbon in kgCO2e/kg
    #[serde(default)]
    pub embodied_carbon: f64,

    /// Embodied energy in MJ/kg
    #[serde(default)]
    pub embodied_energy: f64,

    /// Recycled content percentage
    #[serde(default)]
    pub recycled_content: f64,

    /// Recyclable at end of life
    #[serde(default)]
    pub recyclable: bool,

    /// VOC emissions level
    #[serde(default)]
    pub voc_level: String,

    /// Certifications
    #[serde(default)]
    pub certifications: Vec<String>,

    /// Expected lifespan in years
    #[serde(default)]
    pub lifespan: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaterialCost {
    /// Material cost per unit
    #[serde(default)]
    pub material_cost: f64,

    /// Installation cost per unit
    #[serde(default)]
    pub installation_cost: f64,

    /// Total installed cost per unit
    #[serde(default)]
    pub installed_cost: f64,

    /// Cost unit (per sqm, per m, per piece)
    #[serde(default)]
    pub unit: String,

    /// Currency
    #[serde(default = "default_currency")]
    pub currency: String,

    /// Maintenance cost per year
    #[serde(default)]
    pub maintenance_cost: f64,
}

fn default_currency() -> String {
    "USD".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManufacturerInfo {
    /// Manufacturer name
    pub name: String,

    /// Product line
    #[serde(default)]
    pub product_line: String,

    /// Model number
    #[serde(default)]
    pub model: String,

    /// Country of origin
    #[serde(default)]
    pub country: String,

    /// Lead time in days
    #[serde(default)]
    pub lead_time: u32,

    /// Warranty in years
    #[serde(default)]
    pub warranty: u32,
}

impl MaterialDefinition {
    /// Check if material is suitable for exterior use
    pub fn is_exterior_suitable(&self) -> bool {
        self.applications.iter().any(|app|
            app.contains("exterior") ||
            app.contains("facade") ||
            app.contains("cladding") ||
            app.contains("roof")
        )
    }

    /// Check if material meets fire rating requirement
    pub fn meets_fire_rating(&self, required: &str) -> bool {
        self.fire.as_ref()
            .map(|f| {
                let required_hours = Self::parse_fire_hours(required);
                let actual_hours = Self::parse_fire_hours(&f.rating);
                actual_hours >= required_hours
            })
            .unwrap_or(false)
    }

    /// Parse fire rating to hours
    fn parse_fire_hours(rating: &str) -> f64 {
        if rating.contains("2-hour") || rating.contains("2 hour") {
            2.0
        } else if rating.contains("1-hour") || rating.contains("1 hour") {
            1.0
        } else if rating.contains("30") || rating.contains("0.5") {
            0.5
        } else {
            0.0
        }
    }

    /// Get total installed cost
    pub fn total_cost(&self) -> f64 {
        self.cost.as_ref()
            .map(|c| {
                if c.installed_cost > 0.0 {
                    c.installed_cost
                } else {
                    c.material_cost + c.installation_cost
                }
            })
            .unwrap_or(0.0)
    }

    /// Get R-value for thermal calculations
    pub fn r_value(&self) -> f64 {
        self.thermal.as_ref()
            .map(|t| t.r_value)
            .unwrap_or(0.0)
    }

    /// Get STC rating for acoustic calculations
    pub fn stc_rating(&self) -> u32 {
        self.acoustic.as_ref()
            .map(|a| a.stc)
            .unwrap_or(0)
    }
}

/// Material category enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MaterialCategory {
    Structural,
    Cladding,
    Insulation,
    Glazing,
    Roofing,
    Flooring,
    Ceiling,
    Wall,
    Door,
    Hardware,
    MEP,
    Finish,
}

impl MaterialCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Structural => "structural",
            Self::Cladding => "cladding",
            Self::Insulation => "insulation",
            Self::Glazing => "glazing",
            Self::Roofing => "roofing",
            Self::Flooring => "flooring",
            Self::Ceiling => "ceiling",
            Self::Wall => "wall",
            Self::Door => "door",
            Self::Hardware => "hardware",
            Self::MEP => "mep",
            Self::Finish => "finish",
        }
    }
}
