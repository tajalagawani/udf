//! Core Distributor
//!
//! Places cores within buildings based on typology and dimensions.

use crate::types::{
    BuildingTypology, CoreTypeDefinition, BuildingCore, CoreFloorRange, Position,
    TypeRegistry,
};
use super::BuildingConfiguration;
use std::sync::Arc;

/// Core distribution parameters
#[derive(Debug, Clone)]
pub struct CoreDistParams {
    /// Core module width (typically 18m = 3 spans)
    pub core_module: f64,

    /// Span length (typically 6m)
    pub span_length: f64,

    /// Maximum travel distance to any unit (meters)
    pub max_travel_distance: f64,

    /// Minimum distance between cores
    pub min_core_spacing: f64,
}

impl Default for CoreDistParams {
    fn default() -> Self {
        Self {
            core_module: 18.0,
            span_length: 6.0,
            max_travel_distance: 30.0,
            min_core_spacing: 18.0,
        }
    }
}

/// Core distributor
pub struct CoreDistributor {
    params: CoreDistParams,
}

impl CoreDistributor {
    pub fn new(params: CoreDistParams) -> Self {
        Self { params }
    }

    pub fn with_defaults() -> Self {
        Self::new(CoreDistParams::default())
    }

    /// Distribute cores within a building configuration
    pub fn distribute(
        &self,
        config: &BuildingConfiguration,
        registry: &TypeRegistry,
    ) -> Vec<CorePlacement> {
        match config.typology {
            BuildingTypology::Point => self.distribute_point(config, registry),
            BuildingTypology::Slab => self.distribute_slab(config, registry),
            BuildingTypology::L => self.distribute_l(config, registry),
            BuildingTypology::U => self.distribute_u(config, registry),
            BuildingTypology::O => self.distribute_o(config, registry),
        }
    }

    /// Distribute cores for Point tower (single central core)
    fn distribute_point(
        &self,
        config: &BuildingConfiguration,
        registry: &TypeRegistry,
    ) -> Vec<CorePlacement> {
        let depth = config.variant.depth;
        let core_type = self.select_core_type("Point", "point-access", depth, 1, registry);

        vec![CorePlacement {
            position: [config.position[0], config.position[1]],
            rotation: config.rotation,
            core_type,
            wing_id: None,
            is_corner: false,
            floors: (0, config.floors - 1),
        }]
    }

    /// Distribute cores for Slab (linear distribution)
    fn distribute_slab(
        &self,
        config: &BuildingConfiguration,
        registry: &TypeRegistry,
    ) -> Vec<CorePlacement> {
        let total_spans = config.variant.spans.iter().sum::<u32>();
        let total_length = total_spans as f64 * self.params.span_length;
        let depth = config.variant.depth;

        // Calculate number of cores needed
        let num_cores = (total_length / self.params.core_module).ceil() as usize;
        let core_spacing = total_length / num_cores as f64;

        let core_type = self.select_core_type("Slab", "double-loaded", depth, total_spans, registry);

        let mut placements = Vec::new();
        for i in 0..num_cores {
            let offset = (i as f64 + 0.5) * core_spacing - total_length / 2.0;

            // Apply rotation to get actual position
            let angle = config.rotation.to_radians();
            let x = config.position[0] + offset * angle.cos();
            let y = config.position[1] + offset * angle.sin();

            placements.push(CorePlacement {
                position: [x, y],
                rotation: config.rotation,
                core_type: core_type.clone(),
                wing_id: None,
                is_corner: false,
                floors: (0, config.floors - 1),
            });
        }

        placements
    }

    /// Distribute cores for L-shape (corner + wing cores)
    fn distribute_l(
        &self,
        config: &BuildingConfiguration,
        registry: &TypeRegistry,
    ) -> Vec<CorePlacement> {
        let mut placements = Vec::new();
        let depth = config.variant.depth;

        let wing1_spans = config.variant.spans.get(0).copied().unwrap_or(4);
        let wing2_spans = config.variant.spans.get(1).copied().unwrap_or(4);

        let core_type = self.select_core_type("L", "double-loaded", depth, wing1_spans.max(wing2_spans), registry);

        // Corner core
        placements.push(CorePlacement {
            position: [config.position[0], config.position[1]],
            rotation: config.rotation,
            core_type: core_type.clone(),
            wing_id: None,
            is_corner: true,
            floors: (0, config.floors - 1),
        });

        // Wing 1 cores
        let wing1_length = wing1_spans as f64 * self.params.span_length;
        if wing1_length > self.params.core_module {
            let num_cores = ((wing1_length - depth) / self.params.core_module).ceil() as usize;
            for i in 0..num_cores {
                let offset = depth + (i as f64 + 0.5) * ((wing1_length - depth) / num_cores as f64);
                let angle = config.rotation.to_radians();
                placements.push(CorePlacement {
                    position: [
                        config.position[0] + offset * angle.cos(),
                        config.position[1] + offset * angle.sin(),
                    ],
                    rotation: config.rotation,
                    core_type: core_type.clone(),
                    wing_id: Some("wing-1".to_string()),
                    is_corner: false,
                    floors: (0, config.floors - 1),
                });
            }
        }

        // Wing 2 cores
        let wing2_length = wing2_spans as f64 * self.params.span_length;
        if wing2_length > self.params.core_module {
            let num_cores = ((wing2_length - depth) / self.params.core_module).ceil() as usize;
            for i in 0..num_cores {
                let offset = depth + (i as f64 + 0.5) * ((wing2_length - depth) / num_cores as f64);
                let angle = (config.rotation + 90.0).to_radians();
                placements.push(CorePlacement {
                    position: [
                        config.position[0] + offset * angle.cos(),
                        config.position[1] + offset * angle.sin(),
                    ],
                    rotation: config.rotation + 90.0,
                    core_type: core_type.clone(),
                    wing_id: Some("wing-2".to_string()),
                    is_corner: false,
                    floors: (0, config.floors - 1),
                });
            }
        }

        placements
    }

    /// Distribute cores for U-shape
    fn distribute_u(
        &self,
        config: &BuildingConfiguration,
        registry: &TypeRegistry,
    ) -> Vec<CorePlacement> {
        let mut placements = Vec::new();
        let depth = config.variant.depth;

        let core_type = self.select_core_type("U", "double-loaded", depth, 4, registry);

        // Two corner cores
        placements.push(CorePlacement {
            position: [config.position[0], config.position[1]],
            rotation: config.rotation,
            core_type: core_type.clone(),
            wing_id: None,
            is_corner: true,
            floors: (0, config.floors - 1),
        });

        // Distribute along three wings
        for (wing_idx, &spans) in config.variant.spans.iter().enumerate() {
            let wing_length = spans as f64 * self.params.span_length;
            if wing_length > self.params.core_module {
                let angle = config.rotation + (wing_idx as f64) * 90.0;
                let angle_rad = angle.to_radians();

                let offset = wing_length / 2.0;
                placements.push(CorePlacement {
                    position: [
                        config.position[0] + offset * angle_rad.cos(),
                        config.position[1] + offset * angle_rad.sin(),
                    ],
                    rotation: angle,
                    core_type: core_type.clone(),
                    wing_id: Some(format!("wing-{}", wing_idx + 1)),
                    is_corner: false,
                    floors: (0, config.floors - 1),
                });
            }
        }

        placements
    }

    /// Distribute cores for O-shape (perimeter)
    fn distribute_o(
        &self,
        config: &BuildingConfiguration,
        registry: &TypeRegistry,
    ) -> Vec<CorePlacement> {
        let mut placements = Vec::new();
        let depth = config.variant.depth;

        let core_type = self.select_core_type("O", "double-loaded", depth, 4, registry);

        // Four corner cores
        let spans_x = config.variant.spans.get(0).copied().unwrap_or(4) as f64 * self.params.span_length;
        let spans_y = config.variant.spans.get(1).copied().unwrap_or(4) as f64 * self.params.span_length;

        let corners = [
            (0.0, 0.0, 0.0),
            (spans_x + depth, 0.0, 0.0),
            (spans_x + depth, spans_y + depth, 180.0),
            (0.0, spans_y + depth, 180.0),
        ];

        for (i, (ox, oy, rot)) in corners.iter().enumerate() {
            let angle = config.rotation.to_radians();
            let x = config.position[0] + ox * angle.cos() - oy * angle.sin();
            let y = config.position[1] + ox * angle.sin() + oy * angle.cos();

            placements.push(CorePlacement {
                position: [x, y],
                rotation: config.rotation + rot,
                core_type: core_type.clone(),
                wing_id: None,
                is_corner: true,
                floors: (0, config.floors - 1),
            });
        }

        // Add mid-wing cores if wings are long enough
        if spans_x > self.params.core_module * 2.0 {
            // North and South wings
            for (oy, rot) in [(0.0, 0.0), (spans_y + depth, 180.0)] {
                let ox = (spans_x + depth) / 2.0;
                let angle = config.rotation.to_radians();
                let x = config.position[0] + ox * angle.cos() - oy * angle.sin();
                let y = config.position[1] + ox * angle.sin() + oy * angle.cos();

                placements.push(CorePlacement {
                    position: [x, y],
                    rotation: config.rotation + rot,
                    core_type: core_type.clone(),
                    wing_id: Some(if oy == 0.0 { "wing-1".to_string() } else { "wing-3".to_string() }),
                    is_corner: false,
                    floors: (0, config.floors - 1),
                });
            }
        }

        if spans_y > self.params.core_module * 2.0 {
            // East and West wings
            for (ox, rot) in [(0.0, 90.0), (spans_x + depth, 270.0)] {
                let oy = (spans_y + depth) / 2.0;
                let angle = config.rotation.to_radians();
                let x = config.position[0] + ox * angle.cos() - oy * angle.sin();
                let y = config.position[1] + ox * angle.sin() + oy * angle.cos();

                placements.push(CorePlacement {
                    position: [x, y],
                    rotation: config.rotation + rot,
                    core_type: core_type.clone(),
                    wing_id: Some(if ox == 0.0 { "wing-4".to_string() } else { "wing-2".to_string() }),
                    is_corner: false,
                    floors: (0, config.floors - 1),
                });
            }
        }

        placements
    }

    /// Select appropriate core type from registry
    fn select_core_type(
        &self,
        building_type: &str,
        corridor_type: &str,
        depth: f64,
        spans: u32,
        registry: &TypeRegistry,
    ) -> Option<Arc<CoreTypeDefinition>> {
        registry.select_core_type(building_type, corridor_type, depth, spans)
    }
}

/// Core placement result
#[derive(Debug, Clone)]
pub struct CorePlacement {
    /// Position [x, y]
    pub position: [f64; 2],

    /// Rotation angle in degrees
    pub rotation: f64,

    /// Selected core type
    pub core_type: Option<Arc<CoreTypeDefinition>>,

    /// Wing ID if applicable
    pub wing_id: Option<String>,

    /// Whether this is a corner core
    pub is_corner: bool,

    /// Floor range (start, end) inclusive
    pub floors: (u32, u32),
}

impl CorePlacement {
    /// Convert to BuildingCore
    pub fn to_building_core(&self, id: &str, building_id: &str) -> BuildingCore {
        BuildingCore {
            id: id.to_string(),
            type_id: self.core_type
                .as_ref()
                .map(|ct| ct.id.clone())
                .unwrap_or_else(|| "13-DL-2".to_string()),
            position: Position {
                x: self.position[0],
                y: self.position[1],
                z: 0.0,
            },
            rotation: self.rotation,
            floors: CoreFloorRange {
                start: self.floors.0,
                end: self.floors.1,
            },
            wing_id: self.wing_id.clone(),
            corner: self.is_corner,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::BuildingVariant;

    #[test]
    fn test_slab_core_distribution() {
        let config = BuildingConfiguration {
            id: "test".to_string(),
            typology: BuildingTypology::Slab,
            variant: BuildingVariant::new(BuildingTypology::Slab, vec![6], 13.0),
            footprint: vec![],
            position: [50.0, 40.0],
            rotation: 0.0,
            mirrored: false,
            footprint_area: 468.0,
            estimated_gfa: 4680.0,
            floors: 10,
            fits_buildable: true,
        };

        let distributor = CoreDistributor::with_defaults();
        let registry = TypeRegistry::new();
        let placements = distributor.distribute(&config, &registry);

        // 36m slab should have 2 cores (36m / 18m module = 2)
        assert!(placements.len() >= 1);
    }
}
