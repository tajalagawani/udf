//! Metrics Calculation
//!
//! Urban development metrics and calculations.

use serde::{Deserialize, Serialize};

/// Site Coverage Ratio (SCR) calculator
pub fn calculate_scr(building_footprint: f64, parcel_area: f64) -> f64 {
    if parcel_area > 0.0 {
        building_footprint / parcel_area
    } else {
        0.0
    }
}

/// Floor Area Ratio (FAR) calculator
pub fn calculate_far(total_floor_area: f64, parcel_area: f64) -> f64 {
    if parcel_area > 0.0 {
        total_floor_area / parcel_area
    } else {
        0.0
    }
}

/// Efficiency ratio (NFA/GFA)
pub fn calculate_efficiency(net_area: f64, gross_area: f64) -> f64 {
    if gross_area > 0.0 {
        net_area / gross_area
    } else {
        0.0
    }
}

/// Open space ratio
pub fn calculate_open_space_ratio(open_space: f64, parcel_area: f64) -> f64 {
    if parcel_area > 0.0 {
        open_space / parcel_area
    } else {
        0.0
    }
}

/// Development metrics for a configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DevelopmentMetrics {
    /// Parcel area in sqm
    pub parcel_area: f64,

    /// Building footprint area in sqm
    pub footprint_area: f64,

    /// Total gross floor area in sqm
    pub gfa: f64,

    /// Total net floor area in sqm
    pub nfa: f64,

    /// Site Coverage Ratio
    pub scr: f64,

    /// Floor Area Ratio
    pub far: f64,

    /// Efficiency ratio (NFA/GFA)
    pub efficiency: f64,

    /// Open space area in sqm
    pub open_space: f64,

    /// Open space ratio
    pub open_space_ratio: f64,

    /// Number of floors
    pub floors: u32,

    /// Number of units
    pub units: u32,

    /// Units per hectare density
    pub units_per_hectare: f64,

    /// GFA per unit
    pub gfa_per_unit: f64,
}

impl DevelopmentMetrics {
    pub fn new(
        parcel_area: f64,
        footprint_area: f64,
        gfa: f64,
        nfa: f64,
        floors: u32,
        units: u32,
    ) -> Self {
        let scr = calculate_scr(footprint_area, parcel_area);
        let far = calculate_far(gfa, parcel_area);
        let efficiency = calculate_efficiency(nfa, gfa);
        let open_space = parcel_area - footprint_area;
        let open_space_ratio = calculate_open_space_ratio(open_space, parcel_area);

        let units_per_hectare = if parcel_area > 0.0 {
            units as f64 / (parcel_area / 10000.0)
        } else {
            0.0
        };

        let gfa_per_unit = if units > 0 {
            gfa / units as f64
        } else {
            0.0
        };

        Self {
            parcel_area,
            footprint_area,
            gfa,
            nfa,
            scr,
            far,
            efficiency,
            open_space,
            open_space_ratio,
            floors,
            units,
            units_per_hectare,
            gfa_per_unit,
        }
    }

    /// Check if metrics meet zoning requirements
    pub fn meets_requirements(&self, max_scr: f64, max_far: f64, min_open_space: f64) -> bool {
        self.scr <= max_scr && self.far <= max_far && self.open_space_ratio >= min_open_space
    }

    /// Calculate a normalized score (0-1) for optimization
    pub fn score(&self, weights: &MetricWeights, limits: &MetricLimits) -> f64 {
        let mut score = 0.0;

        // FAR score (higher is better, up to limit)
        let far_score = if limits.max_far > 0.0 {
            (self.far / limits.max_far).min(1.0)
        } else {
            0.0
        };
        score += weights.far * far_score;

        // Efficiency score (higher is better)
        score += weights.efficiency * self.efficiency;

        // Open space score (more is better, but diminishing returns)
        let open_space_score = (self.open_space_ratio / 0.5).min(1.0);
        score += weights.open_space * open_space_score;

        // Unit count score (normalized to expected range)
        let expected_units = self.parcel_area * limits.max_far / 80.0; // Assume 80 sqm/unit
        let unit_score = if expected_units > 0.0 {
            (self.units as f64 / expected_units).min(1.0)
        } else {
            0.0
        };
        score += weights.units * unit_score;

        score
    }
}

/// Weights for metric scoring
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricWeights {
    pub far: f64,
    pub efficiency: f64,
    pub open_space: f64,
    pub units: f64,
}

impl Default for MetricWeights {
    fn default() -> Self {
        Self {
            far: 0.3,
            efficiency: 0.25,
            open_space: 0.15,
            units: 0.3,
        }
    }
}

/// Zoning/constraint limits
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricLimits {
    pub max_scr: f64,
    pub max_far: f64,
    pub max_height: f64,
    pub max_floors: u32,
    pub min_open_space: f64,
}

impl Default for MetricLimits {
    fn default() -> Self {
        Self {
            max_scr: 0.65,
            max_far: 4.5,
            max_height: 30.0,
            max_floors: 10,
            min_open_space: 0.15,
        }
    }
}

/// Daylight access score (0-1)
pub fn calculate_daylight_score(
    building_depth: f64,
    floor_height: f64,
    orientation: f64, // degrees from south
) -> f64 {
    // Simplified daylight model

    // Depth factor: shallower is better (max depth ~18m for good daylight)
    let depth_score = (1.0 - (building_depth - 11.0) / 18.0).clamp(0.0, 1.0);

    // Height factor: taller floors have better light
    let height_score = ((floor_height - 2.4) / 1.0).clamp(0.0, 1.0);

    // Orientation factor: south-facing is best (in northern hemisphere)
    let orientation_rad = orientation.to_radians();
    let orientation_score = 0.5 + 0.5 * orientation_rad.cos();

    // Combine with weights
    depth_score * 0.5 + height_score * 0.2 + orientation_score * 0.3
}

/// View capture score (0-1)
pub fn calculate_view_score(
    building_height: f64,
    floor_level: u32,
    view_direction: f64,      // degrees
    obstruction_height: f64,  // nearest obstruction
    obstruction_distance: f64,
) -> f64 {
    // Height advantage
    let effective_height = building_height * (floor_level as f64 + 1.0) / 10.0;
    let height_advantage = (effective_height - obstruction_height).max(0.0);

    // View angle (higher floor = better view over obstructions)
    let view_angle = if obstruction_distance > 0.0 {
        (height_advantage / obstruction_distance).atan()
    } else {
        std::f64::consts::FRAC_PI_2
    };

    // Normalize view score
    let view_score = (view_angle / std::f64::consts::FRAC_PI_4).min(1.0);

    view_score
}

/// Circulation efficiency score (0-1)
pub fn calculate_circulation_efficiency(
    corridor_area: f64,
    core_area: f64,
    gross_area: f64,
) -> f64 {
    if gross_area > 0.0 {
        let circulation_ratio = (corridor_area + core_area) / gross_area;
        // Optimal circulation is around 15-20%
        let optimal = 0.175;
        let deviation = (circulation_ratio - optimal).abs();
        (1.0 - deviation * 5.0).max(0.0)
    } else {
        0.0
    }
}

/// Unit mix optimization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnitMix {
    pub studio: u32,
    pub one_bed: u32,
    pub two_bed: u32,
    pub three_bed: u32,
    pub four_bed: u32,
    pub penthouse: u32,
}

impl UnitMix {
    pub fn total(&self) -> u32 {
        self.studio + self.one_bed + self.two_bed + self.three_bed + self.four_bed + self.penthouse
    }

    pub fn ratios(&self) -> UnitMixRatios {
        let total = self.total() as f64;
        if total > 0.0 {
            UnitMixRatios {
                studio: self.studio as f64 / total,
                one_bed: self.one_bed as f64 / total,
                two_bed: self.two_bed as f64 / total,
                three_bed: self.three_bed as f64 / total,
                four_bed: self.four_bed as f64 / total,
                penthouse: self.penthouse as f64 / total,
            }
        } else {
            UnitMixRatios::default()
        }
    }

    /// Score how well this mix matches a target
    pub fn score_against_target(&self, target: &UnitMixRatios) -> f64 {
        let actual = self.ratios();
        let diff = (actual.studio - target.studio).abs()
            + (actual.one_bed - target.one_bed).abs()
            + (actual.two_bed - target.two_bed).abs()
            + (actual.three_bed - target.three_bed).abs()
            + (actual.four_bed - target.four_bed).abs()
            + (actual.penthouse - target.penthouse).abs();

        // Lower difference = higher score
        (1.0 - diff / 2.0).max(0.0)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UnitMixRatios {
    pub studio: f64,
    pub one_bed: f64,
    pub two_bed: f64,
    pub three_bed: f64,
    pub four_bed: f64,
    pub penthouse: f64,
}

impl UnitMixRatios {
    pub fn typical_market() -> Self {
        Self {
            studio: 0.10,
            one_bed: 0.35,
            two_bed: 0.35,
            three_bed: 0.15,
            four_bed: 0.03,
            penthouse: 0.02,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scr_calculation() {
        assert!((calculate_scr(500.0, 1000.0) - 0.5).abs() < 1e-10);
    }

    #[test]
    fn test_far_calculation() {
        assert!((calculate_far(4500.0, 1000.0) - 4.5).abs() < 1e-10);
    }

    #[test]
    fn test_efficiency_calculation() {
        assert!((calculate_efficiency(800.0, 1000.0) - 0.8).abs() < 1e-10);
    }

    #[test]
    fn test_development_metrics() {
        let metrics = DevelopmentMetrics::new(
            1000.0,  // parcel
            400.0,   // footprint
            4000.0,  // GFA (10 floors)
            3200.0,  // NFA
            10,      // floors
            40,      // units
        );

        assert!((metrics.scr - 0.4).abs() < 1e-10);
        assert!((metrics.far - 4.0).abs() < 1e-10);
        assert!((metrics.efficiency - 0.8).abs() < 1e-10);
        assert!((metrics.gfa_per_unit - 100.0).abs() < 1e-10);
    }

    #[test]
    fn test_unit_mix_scoring() {
        let mix = UnitMix {
            studio: 10,
            one_bed: 35,
            two_bed: 35,
            three_bed: 15,
            four_bed: 3,
            penthouse: 2,
        };

        let target = UnitMixRatios::typical_market();
        let score = mix.score_against_target(&target);

        // Should be very close to 1.0 since it matches typical
        assert!(score > 0.95);
    }
}
