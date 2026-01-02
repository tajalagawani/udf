//! Building Generator
//!
//! Generates complete building structures from configurations.

use serde::{Deserialize, Serialize};
use crate::geometry::Polygon;
use crate::types::{
    Building, BuildingTypology, BuildingVariant, BuildingGeometry, BuildingMetrics,
    FloorConfiguration, FloorType, FloorUseType, FloorArea, BuildingCore,
    CoreFloorRange, FootprintPolygon, Position, WingGeometry,
};
use super::BuildingConfiguration;
use std::collections::HashMap;

/// Building generation parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildingGenParams {
    /// Floor-to-floor height for typical floors
    pub typical_floor_height: f64,

    /// Ground floor height
    pub ground_floor_height: f64,

    /// Whether to include retail at ground level
    pub ground_retail: bool,

    /// Amenity floors (0-indexed)
    pub amenity_floors: Vec<i32>,

    /// Mechanical floors (0-indexed)
    pub mechanical_floors: Vec<i32>,

    /// Target efficiency (NFA/GFA)
    pub target_efficiency: f64,
}

impl Default for BuildingGenParams {
    fn default() -> Self {
        Self {
            typical_floor_height: 3.0,
            ground_floor_height: 4.5,
            ground_retail: true,
            amenity_floors: vec![1], // Second floor amenity
            mechanical_floors: vec![], // Top floor if needed
            target_efficiency: 0.82,
        }
    }
}

/// Building generator
pub struct BuildingGenerator {
    params: BuildingGenParams,
}

impl BuildingGenerator {
    pub fn new(params: BuildingGenParams) -> Self {
        Self { params }
    }

    pub fn with_defaults() -> Self {
        Self::new(BuildingGenParams::default())
    }

    /// Generate a complete building from a configuration
    pub fn generate(
        &self,
        config: &BuildingConfiguration,
        parcel_id: &str,
        core_type_ids: &[String],
    ) -> Building {
        let building_id = format!("bldg-{}", config.id);

        // Create geometry
        let geometry = self.create_geometry(config);

        // Create cores
        let cores = self.create_cores(&building_id, config, core_type_ids);

        // Create floor configurations
        let floors = self.create_floors(config, &cores);

        // Calculate metrics
        let metrics = self.calculate_metrics(config, &floors);

        Building {
            id: building_id.clone(),
            name: format!("{} Building", config.typology.as_str()),
            typology: config.typology,
            variant: config.variant.clone(),
            parcel_id: parcel_id.to_string(),
            geometry,
            cores,
            floors,
            metrics,
            construction: None,
            mep: None,
            extra: HashMap::new(),
        }
    }

    /// Create building geometry
    fn create_geometry(&self, config: &BuildingConfiguration) -> BuildingGeometry {
        let total_height = self.params.ground_floor_height
            + (config.floors - 1) as f64 * self.params.typical_floor_height;

        // Create wings if applicable
        let wings = self.create_wings(config);

        BuildingGeometry {
            footprint: FootprintPolygon::new(config.footprint.clone()),
            height: total_height,
            floors: config.floors,
            floor_height: self.params.typical_floor_height,
            ground_floor_height: self.params.ground_floor_height,
            position: Position {
                x: config.position[0],
                y: config.position[1],
                z: 0.0,
            },
            rotation: config.rotation,
            wings,
        }
    }

    /// Create wing geometries for L/U/O shapes
    fn create_wings(&self, config: &BuildingConfiguration) -> Vec<WingGeometry> {
        let mut wings = Vec::new();
        let span_length = 6.0; // Standard span

        match config.typology {
            BuildingTypology::L => {
                if config.variant.spans.len() >= 2 {
                    wings.push(WingGeometry {
                        id: "wing-1".to_string(),
                        index: 0,
                        length: config.variant.spans[0] as f64 * span_length,
                        depth: config.variant.depth,
                        spans: config.variant.spans[0],
                        start: Position { x: 0.0, y: 0.0, z: 0.0 },
                        end: Position {
                            x: config.variant.spans[0] as f64 * span_length,
                            y: 0.0,
                            z: 0.0,
                        },
                        angle: 0.0,
                    });
                    wings.push(WingGeometry {
                        id: "wing-2".to_string(),
                        index: 1,
                        length: config.variant.spans[1] as f64 * span_length,
                        depth: config.variant.depth,
                        spans: config.variant.spans[1],
                        start: Position { x: 0.0, y: 0.0, z: 0.0 },
                        end: Position {
                            x: 0.0,
                            y: config.variant.spans[1] as f64 * span_length,
                            z: 0.0,
                        },
                        angle: 90.0,
                    });
                }
            }
            BuildingTypology::U => {
                if config.variant.spans.len() >= 3 {
                    for (i, &spans) in config.variant.spans.iter().enumerate() {
                        wings.push(WingGeometry {
                            id: format!("wing-{}", i + 1),
                            index: i as u32,
                            length: spans as f64 * span_length,
                            depth: config.variant.depth,
                            spans,
                            start: Position { x: 0.0, y: 0.0, z: 0.0 },
                            end: Position { x: 0.0, y: 0.0, z: 0.0 },
                            angle: (i as f64) * 90.0,
                        });
                    }
                }
            }
            BuildingTypology::O => {
                for i in 0..4 {
                    let spans = if i % 2 == 0 {
                        config.variant.spans.get(0).copied().unwrap_or(4)
                    } else {
                        config.variant.spans.get(1).copied().unwrap_or(4)
                    };
                    wings.push(WingGeometry {
                        id: format!("wing-{}", i + 1),
                        index: i as u32,
                        length: spans as f64 * span_length,
                        depth: config.variant.depth,
                        spans,
                        start: Position { x: 0.0, y: 0.0, z: 0.0 },
                        end: Position { x: 0.0, y: 0.0, z: 0.0 },
                        angle: (i as f64) * 90.0,
                    });
                }
            }
            _ => {}
        }

        wings
    }

    /// Create core placements
    fn create_cores(
        &self,
        building_id: &str,
        config: &BuildingConfiguration,
        core_type_ids: &[String],
    ) -> Vec<BuildingCore> {
        let mut cores = Vec::new();
        let core_module = 18.0; // 3 spans = 18m
        let span_length = 6.0;

        match config.typology {
            BuildingTypology::Point => {
                // Single central core
                let core_type = core_type_ids.first()
                    .map(|s| s.as_str())
                    .unwrap_or("18-PT-1");

                cores.push(BuildingCore {
                    id: format!("{}-core-1", building_id),
                    type_id: core_type.to_string(),
                    position: Position {
                        x: config.position[0],
                        y: config.position[1],
                        z: 0.0,
                    },
                    rotation: config.rotation,
                    floors: CoreFloorRange {
                        start: 0,
                        end: config.floors - 1,
                    },
                    wing_id: None,
                    corner: false,
                });
            }
            BuildingTypology::Slab => {
                // Linear distribution
                let total_length = config.variant.spans.iter().sum::<u32>() as f64 * span_length;
                let num_cores = (total_length / core_module).ceil() as usize;

                let core_type = core_type_ids.first()
                    .map(|s| s.as_str())
                    .unwrap_or("13-DL-2");

                for i in 0..num_cores {
                    let offset = (i as f64 + 0.5) * (total_length / num_cores as f64);
                    cores.push(BuildingCore {
                        id: format!("{}-core-{}", building_id, i + 1),
                        type_id: core_type.to_string(),
                        position: Position {
                            x: config.position[0] + offset - total_length / 2.0,
                            y: config.position[1],
                            z: 0.0,
                        },
                        rotation: config.rotation,
                        floors: CoreFloorRange {
                            start: 0,
                            end: config.floors - 1,
                        },
                        wing_id: None,
                        corner: false,
                    });
                }
            }
            BuildingTypology::L | BuildingTypology::U | BuildingTypology::O => {
                // Distribute along wings
                let default_core = core_type_ids.first()
                    .map(|s| s.as_str())
                    .unwrap_or("13-DL-2");

                let mut core_idx = 1;

                // Corner core
                cores.push(BuildingCore {
                    id: format!("{}-core-{}", building_id, core_idx),
                    type_id: default_core.to_string(),
                    position: Position {
                        x: config.position[0],
                        y: config.position[1],
                        z: 0.0,
                    },
                    rotation: config.rotation,
                    floors: CoreFloorRange {
                        start: 0,
                        end: config.floors - 1,
                    },
                    wing_id: None,
                    corner: true,
                });
                core_idx += 1;

                // Wing cores
                for (wing_idx, &spans) in config.variant.spans.iter().enumerate() {
                    let wing_length = spans as f64 * span_length;
                    if wing_length > core_module {
                        cores.push(BuildingCore {
                            id: format!("{}-core-{}", building_id, core_idx),
                            type_id: default_core.to_string(),
                            position: Position {
                                x: config.position[0],
                                y: config.position[1],
                                z: 0.0,
                            },
                            rotation: config.rotation + (wing_idx as f64) * 90.0,
                            floors: CoreFloorRange {
                                start: 0,
                                end: config.floors - 1,
                            },
                            wing_id: Some(format!("wing-{}", wing_idx + 1)),
                            corner: false,
                        });
                        core_idx += 1;
                    }
                }
            }
        }

        cores
    }

    /// Create floor configurations
    fn create_floors(
        &self,
        config: &BuildingConfiguration,
        cores: &[BuildingCore],
    ) -> Vec<FloorConfiguration> {
        let mut floors = Vec::new();

        for level in 0..config.floors as i32 {
            let (floor_type, use_type) = self.determine_floor_type(level, config.floors);

            let gfa = config.footprint_area;
            let nfa = gfa * self.params.target_efficiency;

            floors.push(FloorConfiguration {
                level,
                floor_type,
                use_type,
                units: Vec::new(), // Units added separately
                area: FloorArea {
                    gfa,
                    nfa,
                    circulation: gfa * 0.1,
                    core: gfa * 0.08,
                },
                rooms: Vec::new(),
            });
        }

        floors
    }

    /// Determine floor type and use
    fn determine_floor_type(&self, level: i32, total_floors: u32) -> (FloorType, FloorUseType) {
        if level == 0 {
            if self.params.ground_retail {
                (FloorType::Ground, FloorUseType::Retail)
            } else {
                (FloorType::Ground, FloorUseType::Lobby)
            }
        } else if self.params.amenity_floors.contains(&level) {
            (FloorType::Typical, FloorUseType::Amenity)
        } else if self.params.mechanical_floors.contains(&level)
            || level as u32 == total_floors - 1 && total_floors > 10
        {
            (FloorType::Mechanical, FloorUseType::Mechanical)
        } else if level as u32 >= total_floors - 2 {
            (FloorType::Penthouse, FloorUseType::Residential)
        } else {
            (FloorType::Typical, FloorUseType::Residential)
        }
    }

    /// Calculate building metrics
    fn calculate_metrics(
        &self,
        config: &BuildingConfiguration,
        floors: &[FloorConfiguration],
    ) -> BuildingMetrics {
        let total_gfa: f64 = floors.iter().map(|f| f.area.gfa).sum();
        let total_nfa: f64 = floors.iter().map(|f| f.area.nfa).sum();
        let efficiency = if total_gfa > 0.0 { total_nfa / total_gfa } else { 0.0 };

        // Estimate units based on NFA
        let residential_nfa: f64 = floors.iter()
            .filter(|f| f.use_type == FloorUseType::Residential)
            .map(|f| f.area.nfa)
            .sum();
        let avg_unit_size = 80.0; // sqm
        let total_units = (residential_nfa / avg_unit_size) as u32;

        BuildingMetrics {
            total_gfa,
            total_nfa,
            efficiency,
            total_units,
            unit_mix: HashMap::new(),
            core_count: 0, // Set from cores
            parking_spaces: (total_units as f64 * 0.8) as u32,
            estimated_cost: total_gfa * 3000.0, // $3000/sqm estimate
            revenue_potential: total_nfa * 50.0 * 12.0, // $50/sqm/month
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::BuildingTypology;

    #[test]
    fn test_building_generation() {
        let config = BuildingConfiguration {
            id: "test-1".to_string(),
            typology: BuildingTypology::Slab,
            variant: crate::types::BuildingVariant::new(BuildingTypology::Slab, vec![4], 13.0),
            footprint: vec![[0.0, 0.0], [24.0, 0.0], [24.0, 13.0], [0.0, 13.0]],
            position: [50.0, 40.0],
            rotation: 0.0,
            mirrored: false,
            footprint_area: 312.0,
            estimated_gfa: 3120.0,
            floors: 10,
            fits_buildable: true,
        };

        let generator = BuildingGenerator::with_defaults();
        let building = generator.generate(&config, "parcel-1", &["13-DL-2".to_string()]);

        assert_eq!(building.typology, BuildingTypology::Slab);
        assert!(!building.cores.is_empty());
        assert_eq!(building.floors.len(), 10);
        assert!(building.metrics.total_gfa > 0.0);
    }
}
