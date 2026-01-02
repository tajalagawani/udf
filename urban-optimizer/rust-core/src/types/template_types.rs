//! Building Template Types
//!
//! Template-driven architecture for building typology selection and generation.
//! Templates are JSON-defined configurations that encode best practices for
//! different site conditions, enabling extensibility without code changes.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Template category for organizing building types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TemplateCategory {
    Garden,
    Wrap,
    Podium,
    Tower,
}

impl TemplateCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            TemplateCategory::Garden => "garden",
            TemplateCategory::Wrap => "wrap",
            TemplateCategory::Podium => "podium",
            TemplateCategory::Tower => "tower",
        }
    }
}

/// Complete building template definition
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildingTemplate {
    pub id: String,
    pub name: String,
    pub category: TemplateCategory,
    pub description: Option<String>,
    pub applicability: ApplicabilityRules,
    pub massing: MassingConfig,
    pub parking: ParkingConfig,
    pub unit_mix: HashMap<String, f64>,
    pub construction: ConstructionConfig,
    #[serde(default)]
    pub multi_building: Option<MultiBuildingConfig>,
}

/// Rules for when this template is applicable
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplicabilityRules {
    pub min_area: f64,
    pub max_area: f64,
    #[serde(default)]
    pub aspect_ratio: Option<AspectRatioRange>,
    #[serde(default)]
    pub parcel_types: Vec<String>,
    #[serde(default)]
    pub min_width: Option<f64>,
    #[serde(default)]
    pub min_depth: Option<f64>,
    #[serde(default)]
    pub max_far: Option<f64>,
    #[serde(default)]
    pub min_far: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AspectRatioRange {
    pub min: f64,
    pub max: f64,
}

/// Massing configuration for building geometry
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MassingConfig {
    pub base_typology: String,
    #[serde(default)]
    pub wing_ratios: Vec<f64>,
    #[serde(default)]
    pub depth_options: Vec<f64>,
    #[serde(default)]
    pub courtyard: Option<CourtyardConfig>,
    pub floors: FloorRange,
    #[serde(default)]
    pub setback_multiplier: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CourtyardConfig {
    pub min_ratio: f64,
    pub max_ratio: f64,
    #[serde(default)]
    pub min_width: Option<f64>,
    #[serde(default)]
    pub min_depth: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FloorRange {
    pub min: u32,
    pub max: u32,
}

/// Parking strategy configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParkingConfig {
    pub strategy: ParkingStrategy,
    #[serde(default = "default_parking_ratio")]
    pub ratio: f64,
    #[serde(default)]
    pub levels: Option<u32>,
    #[serde(default)]
    pub location: Option<ParkingLocation>,
    #[serde(default)]
    pub efficiency: Option<f64>,
}

fn default_parking_ratio() -> f64 { 1.0 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ParkingStrategy {
    Surface,
    Podium,
    Wrapped,
    Structured,
    Underground,
    None,
}

impl ParkingStrategy {
    pub fn as_str(&self) -> &'static str {
        match self {
            ParkingStrategy::Surface => "surface",
            ParkingStrategy::Podium => "podium",
            ParkingStrategy::Wrapped => "wrapped",
            ParkingStrategy::Structured => "structured",
            ParkingStrategy::Underground => "underground",
            ParkingStrategy::None => "none",
        }
    }

    /// Area per parking space (m²)
    pub fn area_per_space(&self) -> f64 {
        match self {
            ParkingStrategy::Surface => 28.0,      // 300 SF
            ParkingStrategy::Podium => 30.0,       // 325 SF
            ParkingStrategy::Wrapped => 30.0,      // 325 SF
            ParkingStrategy::Structured => 32.0,   // 350 SF
            ParkingStrategy::Underground => 35.0,  // 375 SF
            ParkingStrategy::None => 0.0,
        }
    }

    /// Efficiency score for scoring
    pub fn efficiency_score(&self) -> f64 {
        match self {
            ParkingStrategy::Surface => 0.60,
            ParkingStrategy::Podium => 0.80,
            ParkingStrategy::Wrapped => 0.90,
            ParkingStrategy::Structured => 0.85,
            ParkingStrategy::Underground => 0.75,
            ParkingStrategy::None => 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ParkingLocation {
    Behind,
    Internal,
    Below,
    Adjacent,
    Distributed,
}

/// Construction type configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConstructionConfig {
    #[serde(rename = "type")]
    pub construction_type: ConstructionType,
    #[serde(default)]
    pub podium_floors: u32,
    #[serde(default)]
    pub max_wood_floors: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConstructionType {
    #[serde(rename = "TypeI")]
    TypeI,      // Fire-resistive (concrete/steel)
    #[serde(rename = "TypeIA")]
    TypeIA,     // Podium + wood frame
    #[serde(rename = "TypeIII")]
    TypeIII,    // Ordinary construction
    #[serde(rename = "TypeV")]
    TypeV,      // Wood frame
    #[serde(rename = "TypeVA")]
    TypeVA,     // Wood frame with sprinklers
}

impl ConstructionType {
    pub fn as_str(&self) -> &'static str {
        match self {
            ConstructionType::TypeI => "TypeI",
            ConstructionType::TypeIA => "TypeIA",
            ConstructionType::TypeIII => "TypeIII",
            ConstructionType::TypeV => "TypeV",
            ConstructionType::TypeVA => "TypeVA",
        }
    }

    /// Cost multiplier relative to wood frame
    pub fn cost_multiplier(&self) -> f64 {
        match self {
            ConstructionType::TypeI => 1.5,
            ConstructionType::TypeIA => 1.2,
            ConstructionType::TypeIII => 1.1,
            ConstructionType::TypeV => 1.0,
            ConstructionType::TypeVA => 1.05,
        }
    }

    /// Efficiency score for scoring
    pub fn efficiency_score(&self) -> f64 {
        match self {
            ConstructionType::TypeI => 0.70,
            ConstructionType::TypeIA => 0.85,
            ConstructionType::TypeIII => 0.90,
            ConstructionType::TypeV => 1.00,
            ConstructionType::TypeVA => 0.95,
        }
    }
}

/// Configuration for multi-building templates (e.g., garden style)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MultiBuildingConfig {
    pub min_buildings: u32,
    pub max_buildings: u32,
    pub spacing: f64,
    pub arrangement: BuildingArrangement,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BuildingArrangement {
    Linear,
    Clustered,
    Courtyard,
    Grid,
}

/// Parking calculation result
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParkingResult {
    pub strategy: ParkingStrategy,
    pub spaces: u32,
    pub levels: u32,
    pub area: f64,
    pub efficiency: f64,
    pub location: Option<ParkingLocation>,
}

impl ParkingResult {
    pub fn none() -> Self {
        Self {
            strategy: ParkingStrategy::None,
            spaces: 0,
            levels: 0,
            area: 0.0,
            efficiency: 1.0,
            location: None,
        }
    }
}

/// Template registry for loading and selecting templates
#[derive(Debug, Clone, Default)]
pub struct TemplateRegistry {
    templates: Vec<BuildingTemplate>,
}

impl TemplateRegistry {
    pub fn new() -> Self {
        Self { templates: Vec::new() }
    }

    pub fn add_template(&mut self, template: BuildingTemplate) {
        self.templates.push(template);
    }

    pub fn templates(&self) -> &[BuildingTemplate] {
        &self.templates
    }

    pub fn get_by_id(&self, id: &str) -> Option<&BuildingTemplate> {
        self.templates.iter().find(|t| t.id == id)
    }

    pub fn get_by_category(&self, category: TemplateCategory) -> Vec<&BuildingTemplate> {
        self.templates.iter().filter(|t| t.category == category).collect()
    }

    pub fn count(&self) -> usize {
        self.templates.len()
    }

    /// Load templates from JSON string
    pub fn load_from_json(&mut self, json: &str) -> Result<(), serde_json::Error> {
        let template: BuildingTemplate = serde_json::from_str(json)?;
        self.add_template(template);
        Ok(())
    }

    /// Load multiple templates from JSON array string
    pub fn load_array_from_json(&mut self, json: &str) -> Result<(), serde_json::Error> {
        let templates: Vec<BuildingTemplate> = serde_json::from_str(json)?;
        for template in templates {
            self.add_template(template);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_template_deserialization() {
        let json = r#"{
            "id": "wrap-three-sided",
            "name": "Three-Sided Wrap",
            "category": "wrap",
            "applicability": {
                "minArea": 3000,
                "maxArea": 20000,
                "parcelTypes": ["TypeII", "TypeU"]
            },
            "massing": {
                "baseTypology": "U",
                "wingRatios": [0.3, 0.4, 0.5],
                "depthOptions": [15, 18, 20],
                "floors": { "min": 4, "max": 6 }
            },
            "parking": {
                "strategy": "wrapped",
                "ratio": 1.0,
                "levels": 1
            },
            "unitMix": {
                "studio": 0.15,
                "1BR": 0.40,
                "2BR": 0.35,
                "3BR": 0.10
            },
            "construction": {
                "type": "TypeV",
                "podiumFloors": 0
            }
        }"#;

        let template: BuildingTemplate = serde_json::from_str(json).unwrap();
        assert_eq!(template.id, "wrap-three-sided");
        assert_eq!(template.category, TemplateCategory::Wrap);
        assert_eq!(template.parking.strategy, ParkingStrategy::Wrapped);
    }

    #[test]
    fn test_parking_strategy_scores() {
        assert_eq!(ParkingStrategy::Wrapped.efficiency_score(), 0.90);
        assert_eq!(ParkingStrategy::Surface.efficiency_score(), 0.60);
    }
}
