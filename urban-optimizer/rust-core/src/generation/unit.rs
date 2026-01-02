//! Unit Placement
//!
//! Places units within buildings based on core types and unit types.

use crate::types::{
    UnitTypeDefinition, CoreTypeDefinition, FloorUnit, Position, TypeRegistry,
};
use super::CorePlacement;
use std::sync::Arc;
use std::collections::HashMap;

/// Unit placement parameters
#[derive(Debug, Clone)]
pub struct UnitPlacementParams {
    /// Target unit mix ratios
    pub unit_mix_target: HashMap<String, f64>,

    /// Priority for corner units (premium locations)
    pub corner_priority: Vec<String>,

    /// Minimum unit area in sqm
    pub min_unit_area: f64,

    /// Maximum unit area in sqm
    pub max_unit_area: f64,
}

impl Default for UnitPlacementParams {
    fn default() -> Self {
        let mut unit_mix = HashMap::new();
        unit_mix.insert("STUDIO".to_string(), 0.10);
        unit_mix.insert("1BR".to_string(), 0.35);
        unit_mix.insert("2BR".to_string(), 0.35);
        unit_mix.insert("3BR".to_string(), 0.15);
        unit_mix.insert("4BR".to_string(), 0.03);
        unit_mix.insert("PH".to_string(), 0.02);

        Self {
            unit_mix_target: unit_mix,
            corner_priority: vec!["3BR".to_string(), "2BR".to_string(), "PH".to_string()],
            min_unit_area: 25.0,
            max_unit_area: 300.0,
        }
    }
}

/// Unit placer
pub struct UnitPlacer {
    params: UnitPlacementParams,
}

impl UnitPlacer {
    pub fn new(params: UnitPlacementParams) -> Self {
        Self { params }
    }

    pub fn with_defaults() -> Self {
        Self::new(UnitPlacementParams::default())
    }

    /// Place units on a floor based on core placements
    pub fn place_units(
        &self,
        floor_level: i32,
        floor_area: f64,
        cores: &[CorePlacement],
        registry: &TypeRegistry,
    ) -> Vec<UnitPlacement> {
        let mut placements = Vec::new();
        let mut unit_counter = 0;

        for (core_idx, core) in cores.iter().enumerate() {
            let core_units = self.place_units_around_core(
                floor_level,
                core,
                core_idx,
                registry,
                &mut unit_counter,
            );
            placements.extend(core_units);
        }

        // Adjust unit mix if needed
        self.optimize_unit_mix(&mut placements, floor_area, registry);

        placements
    }

    /// Place units around a single core
    fn place_units_around_core(
        &self,
        floor_level: i32,
        core: &CorePlacement,
        core_idx: usize,
        registry: &TypeRegistry,
        unit_counter: &mut usize,
    ) -> Vec<UnitPlacement> {
        let mut placements = Vec::new();

        let core_type = match &core.core_type {
            Some(ct) => ct,
            None => return placements,
        };

        // Get unit slots from core type
        for (slot_idx, slot) in core_type.unit_slots.iter().enumerate() {
            *unit_counter += 1;

            // Select appropriate unit type for slot
            let unit_type = self.select_unit_for_slot(
                &slot.compatible_types,
                slot.corner,
                floor_level,
                registry,
            );

            // Calculate position
            let angle = core.rotation.to_radians();
            let slot_x = slot.position.x;
            let slot_y = slot.position.y;

            let x = core.position[0] + slot_x * angle.cos() - slot_y * angle.sin();
            let y = core.position[1] + slot_x * angle.sin() + slot_y * angle.cos();

            placements.push(UnitPlacement {
                id: format!("unit-{}-{}-{}", floor_level, core_idx, slot_idx),
                unit_type,
                position: [x, y],
                orientation: core.rotation + slot.orientation,
                core_id: Some(format!("core-{}", core_idx)),
                slot_id: Some(slot.id.clone()),
                is_corner: slot.corner,
                view_direction: slot.view_direction.clone(),
            });
        }

        placements
    }

    /// Select appropriate unit type for a slot
    fn select_unit_for_slot(
        &self,
        compatible_types: &[String],
        is_corner: bool,
        floor_level: i32,
        registry: &TypeRegistry,
    ) -> Option<Arc<UnitTypeDefinition>> {
        // Priority order based on location
        let priority_order: Vec<&str> = if is_corner {
            vec!["3BR-A", "2BR-A", "2BR-TH", "3BR-B"]
        } else if floor_level >= 8 {
            vec!["2BR-A", "1BR-A", "2BR-B", "STUDIO-A"]
        } else {
            vec!["1BR-A", "2BR-A", "1BR-B", "STUDIO-A", "STUDIO-B"]
        };

        // Try priority order first
        for type_id in priority_order {
            if compatible_types.is_empty() || compatible_types.iter().any(|t| t.contains(type_id.split('-').next().unwrap_or(""))) {
                if let Some(ut) = registry.get_unit_type(type_id) {
                    return Some(ut);
                }
            }
        }

        // Fall back to first compatible type
        for type_id in compatible_types {
            if let Some(ut) = registry.get_unit_type(type_id) {
                return Some(ut);
            }
        }

        // Default
        registry.get_unit_type("1BR-A")
    }

    /// Optimize unit mix across floor
    fn optimize_unit_mix(
        &self,
        _placements: &mut [UnitPlacement],
        _floor_area: f64,
        _registry: &TypeRegistry,
    ) {
        // Could swap unit types to better match target mix
        // For now, leave as-is
    }

    /// Calculate unit statistics
    pub fn calculate_stats(&self, placements: &[UnitPlacement]) -> UnitStats {
        let mut mix = HashMap::new();
        let mut total_area = 0.0;

        for p in placements {
            if let Some(ref ut) = p.unit_type {
                let category = ut.get_category_from_id().to_string();
                *mix.entry(category).or_insert(0) += 1;
                total_area += ut.dimensions.nfa;
            }
        }

        UnitStats {
            total_units: placements.len() as u32,
            unit_mix: mix,
            total_area,
            avg_unit_area: if !placements.is_empty() {
                total_area / placements.len() as f64
            } else {
                0.0
            },
        }
    }
}

/// Unit placement result
#[derive(Debug, Clone)]
pub struct UnitPlacement {
    pub id: String,
    pub unit_type: Option<Arc<UnitTypeDefinition>>,
    pub position: [f64; 2],
    pub orientation: f64,
    pub core_id: Option<String>,
    pub slot_id: Option<String>,
    pub is_corner: bool,
    pub view_direction: Option<String>,
}

impl UnitPlacement {
    /// Convert to FloorUnit
    pub fn to_floor_unit(&self) -> FloorUnit {
        FloorUnit {
            id: self.id.clone(),
            type_id: self.unit_type
                .as_ref()
                .map(|ut| ut.id.clone())
                .unwrap_or_else(|| "1BR-A".to_string()),
            position: Position {
                x: self.position[0],
                y: self.position[1],
                z: 0.0,
            },
            orientation: self.orientation,
            core_id: self.core_id.clone(),
            slot_id: self.slot_id.clone(),
            corner: self.is_corner,
            view_direction: self.view_direction.clone(),
        }
    }
}

/// Unit statistics
#[derive(Debug, Clone)]
pub struct UnitStats {
    pub total_units: u32,
    pub unit_mix: HashMap<String, u32>,
    pub total_area: f64,
    pub avg_unit_area: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unit_placer() {
        let placer = UnitPlacer::with_defaults();
        assert!(placer.params.unit_mix_target.contains_key("1BR"));
    }
}
