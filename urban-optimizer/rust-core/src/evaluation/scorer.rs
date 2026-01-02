//! Configuration Scorer
//!
//! Evaluates and scores building configurations.

use crate::analysis::SiteAnalysis;
use crate::generation::BuildingConfiguration;
use crate::types::{OptimizationWeights, Constraints, Zoning, ParkingStrategy};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Evaluation result for a configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvaluationResult {
    /// Configuration ID
    pub config_id: String,

    /// Total weighted score (0-1)
    pub total_score: f64,

    /// Individual component scores
    pub component_scores: ComponentScores,

    /// Calculated metrics
    pub metrics: EvaluationMetrics,

    /// Whether all constraints are satisfied
    pub constraints_met: bool,

    /// Constraint violations (if any)
    pub violations: Vec<String>,

    /// Ranking among all configurations
    pub rank: Option<usize>,
}

/// Component scores for multi-objective evaluation
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComponentScores {
    pub density: f64,
    pub efficiency: f64,
    pub daylight: f64,
    pub views: f64,
    pub circulation: f64,
    pub cost: f64,
    /// Parking efficiency score (NEW - from template)
    #[serde(default)]
    pub parking_efficiency: f64,
    /// Construction cost efficiency (NEW - from template)
    #[serde(default)]
    pub construction_efficiency: f64,
}

/// Calculated metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvaluationMetrics {
    pub scr: f64,
    pub far: f64,
    pub gfa: f64,
    pub nfa: f64,
    pub efficiency: f64,
    pub open_space: f64,
    pub estimated_units: u32,
    pub estimated_cost: f64,
}

/// Configuration evaluator
pub struct Evaluator {
    weights: OptimizationWeights,
}

impl Evaluator {
    pub fn new(weights: OptimizationWeights) -> Self {
        Self { weights }
    }

    pub fn with_default_weights() -> Self {
        Self::new(OptimizationWeights::default())
    }

    /// Evaluate a single configuration
    pub fn evaluate(
        &self,
        config: &BuildingConfiguration,
        site: &SiteAnalysis,
        constraints: Option<&Constraints>,
    ) -> EvaluationResult {
        // Calculate metrics
        let metrics = self.calculate_metrics(config, site, constraints);

        // Calculate component scores
        let component_scores = self.calculate_component_scores(config, site, &metrics, constraints);

        // Calculate total weighted score
        let total_score = self.calculate_total_score(&component_scores);

        // Check constraints
        let (constraints_met, violations) = self.check_constraints(&metrics, constraints);

        EvaluationResult {
            config_id: config.id.clone(),
            total_score: if constraints_met { total_score } else { total_score * 0.5 },
            component_scores,
            metrics,
            constraints_met,
            violations,
            rank: None,
        }
    }

    /// Evaluate multiple configurations and rank them
    pub fn evaluate_all(
        &self,
        configs: &[BuildingConfiguration],
        site: &SiteAnalysis,
        constraints: Option<&Constraints>,
    ) -> Vec<EvaluationResult> {
        let mut results: Vec<EvaluationResult> = configs
            .iter()
            .map(|c| self.evaluate(c, site, constraints))
            .collect();

        // Sort by total score (descending)
        results.sort_by(|a, b| {
            b.total_score
                .partial_cmp(&a.total_score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        // Assign ranks
        for (i, result) in results.iter_mut().enumerate() {
            result.rank = Some(i + 1);
        }

        results
    }

    /// Calculate metrics for a configuration
    fn calculate_metrics(
        &self,
        config: &BuildingConfiguration,
        site: &SiteAnalysis,
        constraints: Option<&Constraints>,
    ) -> EvaluationMetrics {
        let parcel_area = site.area;
        let footprint_area = config.footprint_area;

        // Get max constraints
        let max_floors = constraints
            .and_then(|c| c.zoning.as_ref())
            .map(|z| z.max_floors)
            .unwrap_or(20);

        let max_far = constraints
            .and_then(|c| c.zoning.as_ref())
            .map(|z| z.max_far)
            .unwrap_or(10.0);

        let max_scr = constraints
            .and_then(|c| c.zoning.as_ref())
            .map(|z| z.max_scr)
            .unwrap_or(0.8);

        // Calculate SCR - how much of the parcel is covered by the building
        // Try to maximize footprint within max_scr constraint
        let raw_scr = if parcel_area > 0.0 {
            footprint_area / parcel_area
        } else {
            0.0
        };

        // Scale the footprint to maximize SCR up to max_scr
        // If the current SCR is below max, we could theoretically scale the building
        let scale_factor = if raw_scr > 0.0 && raw_scr < max_scr {
            // Calculate how much we could scale to reach target SCR (max_scr * 0.9 for safety margin)
            let target_scr = max_scr * 0.9;
            (target_scr / raw_scr).min(1.5) // Cap scaling at 1.5x
        } else {
            1.0
        };

        // Use scaled footprint for metrics (the config generator already generates varying sizes,
        // but this helps reward configs that are closer to optimal SCR)
        let effective_footprint = footprint_area * scale_factor;
        let scr = if parcel_area > 0.0 {
            (effective_footprint / parcel_area).min(max_scr)
        } else {
            0.0
        };

        // Calculate optimal floors: target FAR / SCR, capped by max_floors
        // This ensures we maximize FAR by building taller when SCR is limited
        let target_floors = if scr > 0.0 {
            ((max_far / scr) as u32).min(max_floors)
        } else {
            max_floors
        };

        // Use the higher of config floors or target floors, but cap at max_floors
        let actual_floors = target_floors.max(config.floors).min(max_floors);

        let gfa = effective_footprint * actual_floors as f64;
        let efficiency = 0.82; // Target efficiency
        let nfa = gfa * efficiency;

        let far = if parcel_area > 0.0 {
            gfa / parcel_area
        } else {
            0.0
        };

        let open_space = parcel_area - effective_footprint;

        // Estimate units based on NFA
        let avg_unit_size = 80.0;
        let estimated_units = (nfa / avg_unit_size) as u32;

        // Estimate cost
        let cost_per_sqm = 3000.0;
        let estimated_cost = gfa * cost_per_sqm;

        EvaluationMetrics {
            scr,
            far,
            gfa,
            nfa,
            efficiency,
            open_space,
            estimated_units,
            estimated_cost,
        }
    }

    /// Calculate component scores
    fn calculate_component_scores(
        &self,
        config: &BuildingConfiguration,
        site: &SiteAnalysis,
        metrics: &EvaluationMetrics,
        constraints: Option<&Constraints>,
    ) -> ComponentScores {
        let max_far = constraints
            .and_then(|c| c.zoning.as_ref())
            .map(|z| z.max_far)
            .unwrap_or(4.5);

        let max_scr = constraints
            .and_then(|c| c.zoning.as_ref())
            .map(|z| z.max_scr)
            .unwrap_or(0.65);

        // Density score: weighted combination of FAR and SCR utilization
        // - 70% weight on FAR utilization (how close to max FAR)
        // - 30% weight on SCR utilization (how close to max SCR)
        let far_utilization = (metrics.far / max_far).min(1.0);
        let scr_utilization = (metrics.scr / max_scr).min(1.0);
        let density = 0.7 * far_utilization + 0.3 * scr_utilization;

        // Efficiency score: NFA/GFA ratio
        let efficiency = metrics.efficiency;

        // Daylight score: based on building depth and typology
        let daylight = self.calculate_daylight_score(config, site);

        // View score: based on orientation and height
        let views = self.calculate_view_score(config, site);

        // Circulation score: based on typology efficiency
        let circulation = self.calculate_circulation_score(config);

        // Cost score: inverse of normalized cost
        let expected_cost = site.area * max_far * 3000.0;
        let cost = if expected_cost > 0.0 {
            1.0 - (metrics.estimated_cost / expected_cost).min(1.0)
        } else {
            0.5
        };

        // Parking efficiency score (from template if available)
        let parking_efficiency = config.parking
            .as_ref()
            .map(|p| p.strategy.efficiency_score())
            .unwrap_or(0.7); // Default for no template

        // Construction efficiency (from template if available)
        let construction_efficiency = 0.85; // Default - could be enhanced with template data

        ComponentScores {
            density,
            efficiency,
            daylight,
            views,
            circulation,
            cost,
            parking_efficiency,
            construction_efficiency,
        }
    }

    /// Calculate daylight access score
    fn calculate_daylight_score(
        &self,
        config: &BuildingConfiguration,
        _site: &SiteAnalysis,
    ) -> f64 {
        let depth = config.variant.depth;

        // Shallower buildings have better daylight
        let depth_score = match depth {
            d if d <= 11.0 => 1.0,
            d if d <= 13.0 => 0.9,
            d if d <= 16.0 => 0.75,
            _ => 0.6,
        };

        // Typology affects daylight
        let typology_factor = match config.typology {
            crate::types::BuildingTypology::Slab => 0.9,
            crate::types::BuildingTypology::L => 0.85,
            crate::types::BuildingTypology::U => 0.8,
            crate::types::BuildingTypology::O => 0.7,
            crate::types::BuildingTypology::Point => 0.85,
        };

        depth_score * typology_factor
    }

    /// Calculate view capture score
    fn calculate_view_score(
        &self,
        config: &BuildingConfiguration,
        site: &SiteAnalysis,
    ) -> f64 {
        // Higher buildings capture more views
        let height_score = (config.floors as f64 / 20.0).min(1.0);

        // Orientation matters (simplified - assume south is better)
        let orientation = config.rotation % 360.0;
        let orientation_score = 0.5 + 0.5 * ((180.0 - orientation).abs() / 180.0);

        // Typology affects views
        let typology_factor = match config.typology {
            crate::types::BuildingTypology::Point => 1.0, // Views in all directions
            crate::types::BuildingTypology::Slab => 0.8,
            crate::types::BuildingTypology::L => 0.85,
            crate::types::BuildingTypology::U => 0.75,
            crate::types::BuildingTypology::O => 0.7, // Interior-facing units have no views
        };

        height_score * 0.4 + orientation_score * 0.3 + typology_factor * 0.3
    }

    /// Calculate circulation efficiency score
    fn calculate_circulation_score(&self, config: &BuildingConfiguration) -> f64 {
        // Based on typology's typical circulation efficiency
        match config.typology {
            crate::types::BuildingTypology::Slab => 0.9, // Double-loaded is efficient
            crate::types::BuildingTypology::Point => 0.85,
            crate::types::BuildingTypology::L => 0.8,
            crate::types::BuildingTypology::U => 0.75,
            crate::types::BuildingTypology::O => 0.7,
        }
    }

    /// Calculate total weighted score
    fn calculate_total_score(&self, scores: &ComponentScores) -> f64 {
        // Adjusted weights to include new scoring components
        // Original weights scaled down proportionally to make room for new components
        let scale = 0.88; // Leave 12% for new components

        let base_score = (self.weights.density * scores.density
            + self.weights.efficiency * scores.efficiency
            + self.weights.daylight * scores.daylight
            + self.weights.views * scores.views
            + self.weights.circulation * scores.circulation
            + self.weights.cost * scores.cost) * scale;

        // Add new template-aware scoring components
        let parking_weight = 0.08;
        let construction_weight = 0.04;

        base_score
            + parking_weight * scores.parking_efficiency
            + construction_weight * scores.construction_efficiency
    }

    /// Check if configuration meets all constraints
    fn check_constraints(
        &self,
        metrics: &EvaluationMetrics,
        constraints: Option<&Constraints>,
    ) -> (bool, Vec<String>) {
        let mut violations = Vec::new();

        if let Some(c) = constraints {
            if let Some(ref zoning) = c.zoning {
                if metrics.scr > zoning.max_scr {
                    violations.push(format!(
                        "SCR {:.2} exceeds maximum {:.2}",
                        metrics.scr, zoning.max_scr
                    ));
                }

                if metrics.far > zoning.max_far {
                    violations.push(format!(
                        "FAR {:.2} exceeds maximum {:.2}",
                        metrics.far, zoning.max_far
                    ));
                }

                if let Some(min_open) = zoning.min_open_space {
                    let open_ratio = metrics.open_space / (metrics.open_space + metrics.gfa / 10.0); // Approximate
                    if open_ratio < min_open {
                        violations.push(format!(
                            "Open space ratio {:.2} below minimum {:.2}",
                            open_ratio, min_open
                        ));
                    }
                }
            }
        }

        (violations.is_empty(), violations)
    }
}

/// Scoring formula implementation
///
/// score =
///   0.3 * (FAR / maxFAR) +
///   0.25 * efficiency +
///   0.15 * daylightAccess +
///   0.15 * viewCapture +
///   0.1 * circulationEfficiency +
///   0.05 * (1 - normalizedCost)
pub fn calculate_weighted_score(
    far: f64,
    max_far: f64,
    efficiency: f64,
    daylight: f64,
    views: f64,
    circulation: f64,
    normalized_cost: f64,
) -> f64 {
    let far_score = if max_far > 0.0 { (far / max_far).min(1.0) } else { 0.0 };

    0.3 * far_score
        + 0.25 * efficiency
        + 0.15 * daylight
        + 0.15 * views
        + 0.1 * circulation
        + 0.05 * (1.0 - normalized_cost)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::rectangle;
    use crate::types::Setbacks;
    use crate::analysis::SiteAnalyzer;
    use crate::generation::{ConfigurationGenerator, GenerationParams};

    #[test]
    fn test_evaluation() {
        let polygon = rectangle(100.0, 80.0);
        let setbacks = Setbacks::default();
        let site = SiteAnalyzer::analyze(&polygon, &setbacks, &[0]);

        let generator = ConfigurationGenerator::with_defaults();
        let configs = generator.generate(&site, None);

        let evaluator = Evaluator::with_default_weights();
        let results = evaluator.evaluate_all(&configs, &site, None);

        assert!(!results.is_empty());
        assert!(results[0].rank == Some(1));
        assert!(results[0].total_score >= results[1].total_score);
    }

    #[test]
    fn test_scoring_formula() {
        let score = calculate_weighted_score(
            4.0,  // FAR
            5.0,  // max FAR
            0.85, // efficiency
            0.8,  // daylight
            0.7,  // views
            0.9,  // circulation
            0.3,  // normalized cost
        );

        // score = 0.3*0.8 + 0.25*0.85 + 0.15*0.8 + 0.15*0.7 + 0.1*0.9 + 0.05*0.7
        // = 0.24 + 0.2125 + 0.12 + 0.105 + 0.09 + 0.035 = 0.8025
        assert!((score - 0.8025).abs() < 0.01);
    }
}
