//! Core type definitions for the Urban Optimizer
//!
//! This module provides an extensible type system that supports all types
//! from the provided libraries and allows for easy extension with future schemas.

mod core_types;
mod unit_types;
mod material_types;
mod assembly_types;
mod parcel_types;
mod building_types;
mod registry;
mod schema_extension;
mod template_types;

pub use core_types::*;
pub use unit_types::*;
pub use material_types::*;
pub use assembly_types::*;
pub use parcel_types::*;
pub use building_types::*;
pub use registry::*;
pub use schema_extension::*;
pub use template_types::*;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Site input for optimization
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SiteInput {
    pub polygon: Vec<[f64; 2]>,
    #[serde(default)]
    pub constraints: Option<Constraints>,
    #[serde(default)]
    pub preferences: Option<Preferences>,
    #[serde(default)]
    pub context: Option<SiteContext>,
}

/// Site constraints for zoning, setbacks, etc.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Constraints {
    pub zoning: Option<Zoning>,
    pub setbacks: Option<Setbacks>,
    #[serde(default)]
    pub easements: Vec<Easement>,
    #[serde(default)]
    pub view_corridors: Vec<ViewCorridor>,
    pub shadow_limits: Option<ShadowLimits>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Zoning {
    #[serde(default = "default_zoning_code")]
    pub code: String,
    pub description: Option<String>,
    #[serde(default = "default_max_height")]
    pub max_height: f64,
    #[serde(default = "default_max_floors")]
    pub max_floors: u32,
    #[serde(default = "default_max_far")]
    pub max_far: f64,
    #[serde(default = "default_max_scr")]
    pub max_scr: f64,
    pub min_open_space: Option<f64>,
}

fn default_zoning_code() -> String { "CUSTOM".to_string() }
fn default_max_height() -> f64 { 100.0 }
fn default_max_floors() -> u32 { 30 }
fn default_max_far() -> f64 { 10.0 }
fn default_max_scr() -> f64 { 0.8 }

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Setbacks {
    pub front: f64,
    pub rear: f64,
    pub side: f64,
    pub corner: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Easement {
    #[serde(rename = "type")]
    pub easement_type: String,
    pub width: f64,
    pub location: EasementLocation,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EasementLocation {
    pub side: u32,
    pub offset: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewCorridor {
    pub direction: f64,
    pub width: f64,
    pub protected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShadowLimits {
    pub max_new_shadow: f64,
    pub protected_hours: (u32, u32),
    pub season: String,
}

/// Optimization preferences
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Preferences {
    pub target_density: Option<String>,
    #[serde(default)]
    pub priority_metrics: HashMap<String, f64>,
    #[serde(default)]
    pub unit_mix_target: HashMap<String, f64>,
    #[serde(default)]
    pub amenity_requirements: HashMap<String, bool>,
}

impl Default for Preferences {
    fn default() -> Self {
        let mut priority_metrics = HashMap::new();
        priority_metrics.insert("maxUnits".to_string(), 0.4);
        priority_metrics.insert("efficiency".to_string(), 0.3);
        priority_metrics.insert("viewCapture".to_string(), 0.2);
        priority_metrics.insert("communitySpace".to_string(), 0.1);

        let mut unit_mix_target = HashMap::new();
        unit_mix_target.insert("studio".to_string(), 0.15);
        unit_mix_target.insert("1BR".to_string(), 0.35);
        unit_mix_target.insert("2BR".to_string(), 0.35);
        unit_mix_target.insert("3BR".to_string(), 0.15);

        Self {
            target_density: Some("high".to_string()),
            priority_metrics,
            unit_mix_target,
            amenity_requirements: HashMap::new(),
        }
    }
}

/// Site context information
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SiteContext {
    pub location: Option<Location>,
    #[serde(default)]
    pub streets: Vec<Street>,
    pub transit: Option<TransitInfo>,
    pub views: Option<Vec<ViewOpportunity>>,
    pub solar: Option<SolarInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Location {
    pub city: String,
    pub country: String,
    pub coordinates: Option<Coordinates>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Coordinates {
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Street {
    pub side: u32,
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub street_type: String,
    pub width: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransitInfo {
    pub nearest_station: Option<Station>,
    #[serde(default)]
    pub bus_stops: Vec<BusStop>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Station {
    #[serde(rename = "type")]
    pub station_type: String,
    pub name: String,
    pub distance: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusStop {
    pub lines: Vec<String>,
    pub distance: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewOpportunity {
    pub direction: f64,
    pub quality: String,
    pub value: f64,
    pub angle: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SolarInfo {
    pub optimal_orientation: f64,
    pub annual_radiation: f64,
    pub rooftop_potential: f64,
}

/// Optimization result containing all generated data
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OptimizationResult {
    pub version: String,
    pub metadata: Metadata,
    pub parcels: Vec<ParcelResult>,
    pub buildings: Vec<BuildingResult>,
    pub cores: Vec<CoreResult>,
    pub summary: Summary,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Metadata {
    pub name: String,
    pub created: String,
    pub project_id: String,
    pub generator: Generator,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Generator {
    pub name: String,
    pub version: String,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParcelResult {
    pub id: String,
    pub typology: String,
    pub geometry: GeoJsonPolygon,
    pub metrics: ParcelMetrics,
    pub configuration: ParcelConfiguration,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeoJsonPolygon {
    #[serde(rename = "type")]
    pub geo_type: String,
    pub coordinates: Vec<Vec<[f64; 2]>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParcelMetrics {
    pub area: f64,
    pub scr: f64,
    pub far: f64,
    pub open_space: f64,
    pub open_space_ratio: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParcelConfiguration {
    pub building_typology: String,
    pub variant: String,
    pub spans: Vec<u32>,
    pub depth: f64,
    pub rotation: f64,
    pub score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildingResult {
    pub id: String,
    pub typology: String,
    pub parcel_id: String,
    pub core_ids: Vec<String>,
    pub geometry: BuildingResultGeometry,
    pub metrics: BuildingResultMetrics,
    pub floors: Vec<FloorResult>,
    /// Template information (if generated from template)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template: Option<TemplateInfo>,
    /// Parking result (if calculated)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parking: Option<ParkingResultOutput>,
}

/// Template information in output
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateInfo {
    pub id: String,
    pub name: String,
    pub category: String,
}

/// Parking result in output
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParkingResultOutput {
    pub strategy: String,
    pub spaces: u32,
    pub levels: u32,
    pub efficiency: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildingResultGeometry {
    pub footprint: GeoJsonPolygon,
    pub height: f64,
    pub floors: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildingResultMetrics {
    pub gfa: f64,
    pub nfa: f64,
    pub efficiency: f64,
    pub total_units: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FloorResult {
    pub level: i32,
    pub floor_type: String,
    pub units: Vec<UnitResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnitResult {
    pub id: String,
    pub type_id: String,
    pub position: Position,
    pub orientation: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Position {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoreResult {
    pub id: String,
    pub type_id: String,
    pub building_id: String,
    pub position: Position,
    pub rotation: f64,
    pub floors: FloorRange,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FloorRange {
    pub start: u32,
    pub end: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub optimization: OptimizationSummary,
    pub metrics: TotalMetrics,
    pub unit_mix: HashMap<String, u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OptimizationSummary {
    pub input_area: f64,
    pub configurations_generated: u32,
    pub configurations_evaluated: u32,
    pub optimization_time: u64,
    pub selected_score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TotalMetrics {
    pub total_gfa: f64,
    pub total_nfa: f64,
    pub total_units: u32,
    pub parking_spaces: u32,
    pub efficiency: f64,
    pub far: f64,
    pub scr: f64,
}

/// Optimization weights for scoring configurations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizationWeights {
    pub density: f64,
    pub efficiency: f64,
    pub daylight: f64,
    pub views: f64,
    pub circulation: f64,
    pub cost: f64,
}

impl Default for OptimizationWeights {
    fn default() -> Self {
        Self {
            density: 0.45,      // Increased from 0.3 - prioritize FAR utilization
            efficiency: 0.20,   // Reduced from 0.25
            daylight: 0.12,     // Reduced from 0.15
            views: 0.10,        // Reduced from 0.15
            circulation: 0.08,  // Reduced from 0.1
            cost: 0.05,
        }
    }
}
