//! Building Type Definitions
//!
//! Represents complete building configurations including geometry,
//! cores, floors, and units.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use super::{BuildingTypology, BuildingVariant, Position};

/// Complete building definition
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Building {
    /// Unique identifier
    pub id: String,

    /// Building name
    #[serde(default)]
    pub name: String,

    /// Building typology
    pub typology: BuildingTypology,

    /// Building variant configuration
    pub variant: BuildingVariant,

    /// Parent parcel ID
    pub parcel_id: String,

    /// Geometry
    pub geometry: BuildingGeometry,

    /// Cores in this building
    #[serde(default)]
    pub cores: Vec<BuildingCore>,

    /// Floor configurations
    #[serde(default)]
    pub floors: Vec<FloorConfiguration>,

    /// Building metrics
    pub metrics: BuildingMetrics,

    /// Construction details
    pub construction: Option<ConstructionDetails>,

    /// MEP systems (if LOD >= 350)
    pub mep: Option<MEPSystems>,

    /// Additional properties for extensibility
    #[serde(flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildingGeometry {
    /// Footprint polygon (GeoJSON style)
    pub footprint: FootprintPolygon,

    /// Total height in meters
    pub height: f64,

    /// Number of floors
    pub floors: u32,

    /// Floor-to-floor height
    #[serde(default = "default_floor_height")]
    pub floor_height: f64,

    /// Ground floor height (may be taller)
    #[serde(default = "default_ground_height")]
    pub ground_floor_height: f64,

    /// Position relative to parcel
    pub position: Position,

    /// Rotation angle in degrees
    #[serde(default)]
    pub rotation: f64,

    /// Wings for L/U/O shapes
    #[serde(default)]
    pub wings: Vec<WingGeometry>,
}

fn default_floor_height() -> f64 {
    3.0
}

fn default_ground_height() -> f64 {
    4.5
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FootprintPolygon {
    #[serde(rename = "type")]
    pub geo_type: String,
    pub coordinates: Vec<Vec<[f64; 2]>>,
}

impl FootprintPolygon {
    pub fn new(coords: Vec<[f64; 2]>) -> Self {
        // Ensure polygon is closed
        let mut coordinates = coords.clone();
        if coordinates.first() != coordinates.last() {
            if let Some(first) = coordinates.first().cloned() {
                coordinates.push(first);
            }
        }
        Self {
            geo_type: "Polygon".to_string(),
            coordinates: vec![coordinates],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WingGeometry {
    /// Wing identifier
    pub id: String,

    /// Wing index (0-3 for O-shape)
    pub index: u32,

    /// Wing length in meters
    pub length: f64,

    /// Wing depth in meters
    pub depth: f64,

    /// Number of spans
    pub spans: u32,

    /// Start position
    pub start: Position,

    /// End position
    pub end: Position,

    /// Angle relative to building origin
    pub angle: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildingCore {
    /// Core ID
    pub id: String,

    /// Core type ID (references core-types.json)
    pub type_id: String,

    /// Position within building
    pub position: Position,

    /// Rotation angle
    #[serde(default)]
    pub rotation: f64,

    /// Floor range this core serves
    pub floors: CoreFloorRange,

    /// Wing ID (if applicable)
    pub wing_id: Option<String>,

    /// Whether this is a corner core
    #[serde(default)]
    pub corner: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoreFloorRange {
    pub start: u32,
    pub end: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FloorConfiguration {
    /// Floor level (0 = ground, negative for below grade)
    pub level: i32,

    /// Floor type
    pub floor_type: FloorType,

    /// Use type for this floor
    pub use_type: FloorUseType,

    /// Units on this floor
    #[serde(default)]
    pub units: Vec<FloorUnit>,

    /// Floor area
    pub area: FloorArea,

    /// Rooms (if LOD >= 300)
    #[serde(default)]
    pub rooms: Vec<RoomConfig>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FloorType {
    Ground,
    Typical,
    Podium,
    Transfer,
    Mechanical,
    Roof,
    Penthouse,
    Basement,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FloorUseType {
    Residential,
    Retail,
    Office,
    Hotel,
    Amenity,
    Parking,
    Mechanical,
    Lobby,
    Mixed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FloorUnit {
    /// Unit ID
    pub id: String,

    /// Unit type ID (references unit-types.json)
    pub type_id: String,

    /// Position on floor
    pub position: Position,

    /// Orientation angle
    #[serde(default)]
    pub orientation: f64,

    /// Core ID this unit is attached to
    pub core_id: Option<String>,

    /// Slot ID within core
    pub slot_id: Option<String>,

    /// Whether this is a corner unit
    #[serde(default)]
    pub corner: bool,

    /// View direction (for premium calculation)
    #[serde(default)]
    pub view_direction: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FloorArea {
    /// Gross floor area
    pub gfa: f64,

    /// Net floor area
    pub nfa: f64,

    /// Circulation area
    #[serde(default)]
    pub circulation: f64,

    /// Core area
    #[serde(default)]
    pub core: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoomConfig {
    /// Room ID
    pub id: String,

    /// Room name
    pub name: String,

    /// Room type
    pub room_type: String,

    /// Area in sqm
    pub area: f64,

    /// Position
    pub position: Position,

    /// Dimensions
    pub width: f64,
    pub depth: f64,

    /// Parent unit ID
    pub unit_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildingMetrics {
    /// Total gross floor area
    pub total_gfa: f64,

    /// Total net floor area
    pub total_nfa: f64,

    /// Efficiency ratio (NFA/GFA)
    pub efficiency: f64,

    /// Total unit count
    pub total_units: u32,

    /// Unit mix breakdown
    #[serde(default)]
    pub unit_mix: HashMap<String, u32>,

    /// Core count
    pub core_count: u32,

    /// Parking spaces (if applicable)
    #[serde(default)]
    pub parking_spaces: u32,

    /// Construction cost estimate
    #[serde(default)]
    pub estimated_cost: f64,

    /// Revenue potential
    #[serde(default)]
    pub revenue_potential: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConstructionDetails {
    /// Structural system
    pub structural_system: String,

    /// Foundation type
    pub foundation: String,

    /// Facade system
    pub facade: String,

    /// Primary materials
    #[serde(default)]
    pub materials: Vec<MaterialReference>,

    /// Assembly references
    #[serde(default)]
    pub assemblies: Vec<AssemblyReference>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaterialReference {
    pub material_id: String,
    pub application: String,
    pub quantity: f64,
    pub unit: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssemblyReference {
    pub assembly_id: String,
    pub application: String,
    pub area: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MEPSystems {
    /// HVAC system
    pub hvac: Option<HVACConfig>,

    /// Plumbing
    pub plumbing: Option<PlumbingConfig>,

    /// Electrical
    pub electrical: Option<ElectricalConfig>,

    /// Fire protection
    pub fire_protection: Option<FireProtectionConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HVACConfig {
    pub system_type: String,
    pub zones: u32,
    #[serde(default)]
    pub ducts: Vec<DuctRun>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuctRun {
    pub id: String,
    pub size: String,
    pub length: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlumbingConfig {
    pub risers: u32,
    pub fixture_count: u32,
    #[serde(default)]
    pub pipes: Vec<PipeRun>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipeRun {
    pub id: String,
    pub diameter: String,
    pub length: f64,
    pub material: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ElectricalConfig {
    pub service_size: String,
    pub panels: u32,
    #[serde(default)]
    pub conduits: Vec<ConduitRun>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConduitRun {
    pub id: String,
    pub size: String,
    pub length: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FireProtectionConfig {
    pub system_type: String,
    pub heads: u32,
    #[serde(default)]
    pub pipes: Vec<PipeRun>,
}

impl Building {
    /// Calculate total GFA
    pub fn calculate_gfa(&self) -> f64 {
        self.floors.iter().map(|f| f.area.gfa).sum()
    }

    /// Calculate total NFA
    pub fn calculate_nfa(&self) -> f64 {
        self.floors.iter().map(|f| f.area.nfa).sum()
    }

    /// Calculate efficiency
    pub fn calculate_efficiency(&self) -> f64 {
        let gfa = self.calculate_gfa();
        if gfa > 0.0 {
            self.calculate_nfa() / gfa
        } else {
            0.0
        }
    }

    /// Count total units
    pub fn count_units(&self) -> u32 {
        self.floors.iter()
            .flat_map(|f| &f.units)
            .count() as u32
    }

    /// Get unit mix breakdown
    pub fn get_unit_mix(&self) -> HashMap<String, u32> {
        let mut mix = HashMap::new();
        for floor in &self.floors {
            for unit in &floor.units {
                *mix.entry(unit.type_id.clone()).or_insert(0) += 1;
            }
        }
        mix
    }
}
