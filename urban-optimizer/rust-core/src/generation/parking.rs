//! Parking Integration Module
//!
//! Calculates parking requirements based on template configuration
//! and site characteristics. Supports multiple parking strategies:
//! - Surface parking
//! - Podium parking
//! - Wrapped (internal) parking
//! - Structured parking
//! - Underground parking

use crate::analysis::SiteAnalysis;
use crate::types::{
    BuildingTemplate, ParkingConfig, ParkingStrategy, ParkingResult, ParkingLocation,
};

/// Calculate parking for a building configuration
pub fn calculate_parking(
    total_units: u32,
    template: &BuildingTemplate,
    site: &SiteAnalysis,
    footprint_area: f64,
) -> ParkingResult {
    let required_spaces = (total_units as f64 * template.parking.ratio) as u32;

    if required_spaces == 0 {
        return ParkingResult::none();
    }

    match template.parking.strategy {
        ParkingStrategy::Surface => calculate_surface_parking(site, required_spaces),
        ParkingStrategy::Podium => calculate_podium_parking(footprint_area, required_spaces, template),
        ParkingStrategy::Wrapped => calculate_wrapped_parking(footprint_area, required_spaces, template),
        ParkingStrategy::Structured => calculate_structured_parking(footprint_area, required_spaces, template),
        ParkingStrategy::Underground => calculate_underground_parking(footprint_area, required_spaces),
        ParkingStrategy::None => ParkingResult::none(),
    }
}

/// Surface parking calculation
fn calculate_surface_parking(site: &SiteAnalysis, required_spaces: u32) -> ParkingResult {
    let area_per_space = ParkingStrategy::Surface.area_per_space();
    let total_area = required_spaces as f64 * area_per_space;

    // Check if there's enough remaining site area
    let available_area = site.area - site.buildable_area;
    let spaces = if total_area <= available_area {
        required_spaces
    } else {
        (available_area / area_per_space) as u32
    };

    ParkingResult {
        strategy: ParkingStrategy::Surface,
        spaces,
        levels: 1,
        area: spaces as f64 * area_per_space,
        efficiency: ParkingStrategy::Surface.efficiency_score(),
        location: Some(ParkingLocation::Distributed),
    }
}

/// Podium parking calculation
fn calculate_podium_parking(
    footprint_area: f64,
    required_spaces: u32,
    template: &BuildingTemplate,
) -> ParkingResult {
    let area_per_space = ParkingStrategy::Podium.area_per_space();
    let efficiency = template.parking.efficiency.unwrap_or(0.80);

    // Spaces per level = footprint × efficiency / area per space
    let spaces_per_level = (footprint_area * efficiency / area_per_space) as u32;

    // Calculate required levels
    let levels = if spaces_per_level > 0 {
        ((required_spaces as f64) / (spaces_per_level as f64)).ceil() as u32
    } else {
        1
    };
    let levels = levels.min(template.parking.levels.unwrap_or(3));

    let total_spaces = levels * spaces_per_level;

    ParkingResult {
        strategy: ParkingStrategy::Podium,
        spaces: total_spaces.min(required_spaces),
        levels,
        area: levels as f64 * footprint_area,
        efficiency,
        location: Some(ParkingLocation::Below),
    }
}

/// Wrapped (internal courtyard) parking calculation
fn calculate_wrapped_parking(
    footprint_area: f64,
    required_spaces: u32,
    template: &BuildingTemplate,
) -> ParkingResult {
    let area_per_space = ParkingStrategy::Wrapped.area_per_space();
    let efficiency = template.parking.efficiency.unwrap_or(0.85);

    // For wrapped parking, use courtyard ratio to estimate parking footprint
    let courtyard_ratio = template.massing.courtyard
        .as_ref()
        .map(|c| (c.min_ratio + c.max_ratio) / 2.0)
        .unwrap_or(0.35);

    // Parking core area is roughly the courtyard area
    let parking_footprint = footprint_area * courtyard_ratio / (1.0 - courtyard_ratio);
    let spaces_per_level = (parking_footprint * efficiency / area_per_space) as u32;

    let levels = if spaces_per_level > 0 {
        ((required_spaces as f64) / (spaces_per_level as f64)).ceil() as u32
    } else {
        1
    };
    let levels = levels.min(template.parking.levels.unwrap_or(5));

    let total_spaces = levels * spaces_per_level;

    ParkingResult {
        strategy: ParkingStrategy::Wrapped,
        spaces: total_spaces.min(required_spaces * 2), // Allow up to 2x for efficiency
        levels,
        area: levels as f64 * parking_footprint,
        efficiency,
        location: Some(ParkingLocation::Internal),
    }
}

/// Structured parking calculation
fn calculate_structured_parking(
    footprint_area: f64,
    required_spaces: u32,
    template: &BuildingTemplate,
) -> ParkingResult {
    let area_per_space = ParkingStrategy::Structured.area_per_space();
    let efficiency = template.parking.efficiency.unwrap_or(0.85);

    // Structured parking takes ~30% of footprint
    let parking_footprint = footprint_area * 0.30;
    let spaces_per_level = (parking_footprint * efficiency / area_per_space) as u32;

    let levels = if spaces_per_level > 0 {
        ((required_spaces as f64) / (spaces_per_level as f64)).ceil() as u32
    } else {
        1
    };
    let levels = levels.min(template.parking.levels.unwrap_or(6));

    let total_spaces = levels * spaces_per_level;

    ParkingResult {
        strategy: ParkingStrategy::Structured,
        spaces: total_spaces.min(required_spaces * 2),
        levels,
        area: levels as f64 * parking_footprint,
        efficiency,
        location: Some(ParkingLocation::Adjacent),
    }
}

/// Underground parking calculation
fn calculate_underground_parking(
    footprint_area: f64,
    required_spaces: u32,
) -> ParkingResult {
    let area_per_space = ParkingStrategy::Underground.area_per_space();
    let efficiency = 0.80;

    let spaces_per_level = (footprint_area * efficiency / area_per_space) as u32;

    let levels = if spaces_per_level > 0 {
        ((required_spaces as f64) / (spaces_per_level as f64)).ceil() as u32
    } else {
        1
    };
    let levels = levels.min(3); // Max 3 underground levels typically

    let total_spaces = levels * spaces_per_level;

    ParkingResult {
        strategy: ParkingStrategy::Underground,
        spaces: total_spaces.min(required_spaces),
        levels,
        area: levels as f64 * footprint_area,
        efficiency,
        location: Some(ParkingLocation::Below),
    }
}

/// Validate parking meets requirements
pub fn validate_parking(result: &ParkingResult, required_spaces: u32) -> bool {
    result.spaces >= (required_spaces as f64 * 0.8) as u32 // Allow 20% shortfall
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parking_strategy_area() {
        assert_eq!(ParkingStrategy::Surface.area_per_space(), 28.0);
        assert_eq!(ParkingStrategy::Structured.area_per_space(), 32.0);
    }

    #[test]
    fn test_parking_efficiency_scores() {
        assert!(ParkingStrategy::Wrapped.efficiency_score() > ParkingStrategy::Surface.efficiency_score());
    }
}
