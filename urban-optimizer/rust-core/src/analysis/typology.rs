//! Typology Detection
//!
//! Advanced typology analysis and classification.

use crate::geometry::{Polygon, Point2D};
use crate::types::{ParcelTypology, BuildingTypology, ParcelEdge, EdgeType};
use std::f64::consts::PI;

/// Typology analysis configuration
#[derive(Debug, Clone)]
pub struct TypologyConfig {
    /// Angle tolerance for parallel/perpendicular detection (degrees)
    pub angle_tolerance: f64,

    /// Minimum edge length to consider as a side (meters)
    pub min_edge_length: f64,

    /// Maximum angle difference for edges to be considered same direction (degrees)
    pub same_direction_threshold: f64,
}

impl Default for TypologyConfig {
    fn default() -> Self {
        Self {
            angle_tolerance: 15.0,
            min_edge_length: 5.0,
            same_direction_threshold: 10.0,
        }
    }
}

/// Detailed typology analysis result
#[derive(Debug, Clone)]
pub struct TypologyAnalysis {
    /// Detected parcel typology
    pub parcel_typology: ParcelTypology,

    /// Recommended building typologies in order of preference
    pub recommended_buildings: Vec<BuildingTypology>,

    /// Primary street frontage direction (degrees from north)
    pub primary_frontage: f64,

    /// Secondary street frontage direction (if any)
    pub secondary_frontage: Option<f64>,

    /// Whether the parcel has a corner condition
    pub is_corner: bool,

    /// Whether the parcel is through-block
    pub is_through_block: bool,

    /// Estimated optimal building footprint percentage
    pub optimal_coverage: f64,

    /// Analysis confidence (0-1)
    pub confidence: f64,
}

/// Advanced typology detector
pub struct TypologyDetector {
    config: TypologyConfig,
}

impl TypologyDetector {
    pub fn new(config: TypologyConfig) -> Self {
        Self { config }
    }

    pub fn with_defaults() -> Self {
        Self::new(TypologyConfig::default())
    }

    /// Perform comprehensive typology analysis
    pub fn analyze(&self, polygon: &Polygon, edges: &[ParcelEdge]) -> TypologyAnalysis {
        // Filter significant street edges
        let street_edges: Vec<&ParcelEdge> = edges
            .iter()
            .filter(|e| e.edge_type == EdgeType::Street && e.length >= self.config.min_edge_length)
            .collect();

        let parcel_typology = self.classify_parcel(&street_edges);
        let (is_corner, is_through_block) = self.detect_special_conditions(&street_edges);

        let primary_frontage = street_edges
            .first()
            .map(|e| e.angle)
            .unwrap_or(0.0);

        let secondary_frontage = if street_edges.len() > 1 {
            Some(street_edges[1].angle)
        } else {
            None
        };

        let recommended_buildings = self.recommend_buildings(
            parcel_typology,
            polygon,
            is_corner,
            is_through_block,
        );

        let optimal_coverage = self.estimate_optimal_coverage(parcel_typology, polygon);
        let confidence = self.calculate_confidence(&street_edges, polygon);

        TypologyAnalysis {
            parcel_typology,
            recommended_buildings,
            primary_frontage,
            secondary_frontage,
            is_corner,
            is_through_block,
            optimal_coverage,
            confidence,
        }
    }

    /// Classify parcel typology
    fn classify_parcel(&self, street_edges: &[&ParcelEdge]) -> ParcelTypology {
        match street_edges.len() {
            0 | 1 => ParcelTypology::TypeI,
            2 => {
                if self.are_edges_parallel(street_edges[0], street_edges[1]) {
                    ParcelTypology::TypeII
                } else if self.are_edges_perpendicular(street_edges[0], street_edges[1]) {
                    ParcelTypology::TypeL
                } else {
                    // Irregular angle relationship
                    ParcelTypology::TypeL
                }
            }
            3 => ParcelTypology::TypeU,
            _ => ParcelTypology::TypeO,
        }
    }

    /// Check if two edges are parallel
    fn are_edges_parallel(&self, e1: &ParcelEdge, e2: &ParcelEdge) -> bool {
        let diff = (e1.angle - e2.angle).abs();
        let normalized = if diff > 180.0 { 360.0 - diff } else { diff };
        normalized < self.config.angle_tolerance
            || (180.0 - normalized).abs() < self.config.angle_tolerance
    }

    /// Check if two edges are perpendicular
    fn are_edges_perpendicular(&self, e1: &ParcelEdge, e2: &ParcelEdge) -> bool {
        let diff = (e1.angle - e2.angle).abs();
        let normalized = if diff > 180.0 { 360.0 - diff } else { diff };
        (90.0 - normalized).abs() < self.config.angle_tolerance
    }

    /// Detect special conditions (corner, through-block)
    fn detect_special_conditions(&self, street_edges: &[&ParcelEdge]) -> (bool, bool) {
        if street_edges.len() < 2 {
            return (false, false);
        }

        let mut is_corner = false;
        let mut is_through_block = false;

        for i in 0..street_edges.len() {
            for j in (i + 1)..street_edges.len() {
                if self.are_edges_perpendicular(street_edges[i], street_edges[j]) {
                    is_corner = true;
                } else if self.are_edges_parallel(street_edges[i], street_edges[j]) {
                    is_through_block = true;
                }
            }
        }

        (is_corner, is_through_block)
    }

    /// Recommend building typologies in order of preference
    fn recommend_buildings(
        &self,
        parcel_typology: ParcelTypology,
        polygon: &Polygon,
        is_corner: bool,
        is_through_block: bool,
    ) -> Vec<BuildingTypology> {
        let (width, height) = polygon.bounding_box_size();
        let aspect_ratio = if height > 0.0 { width / height } else { 1.0 };
        let area = polygon.area();

        let mut recommendations = parcel_typology.compatible_building_types();

        // Adjust recommendations based on parcel characteristics
        if area < 500.0 {
            // Small parcel: prefer Point
            if let Some(pos) = recommendations.iter().position(|&t| t == BuildingTypology::Point) {
                recommendations.remove(pos);
                recommendations.insert(0, BuildingTypology::Point);
            }
        } else if aspect_ratio > 2.5 {
            // Long narrow parcel: prefer Slab
            if let Some(pos) = recommendations.iter().position(|&t| t == BuildingTypology::Slab) {
                recommendations.remove(pos);
                recommendations.insert(0, BuildingTypology::Slab);
            }
        } else if is_corner {
            // Corner: L-shape is often optimal
            if let Some(pos) = recommendations.iter().position(|&t| t == BuildingTypology::L) {
                recommendations.remove(pos);
                recommendations.insert(0, BuildingTypology::L);
            }
        } else if is_through_block && area > 2000.0 {
            // Large through-block: U or O shape
            if let Some(pos) = recommendations.iter().position(|&t| t == BuildingTypology::U) {
                recommendations.remove(pos);
                recommendations.insert(0, BuildingTypology::U);
            }
        }

        recommendations
    }

    /// Estimate optimal site coverage for the typology
    fn estimate_optimal_coverage(&self, typology: ParcelTypology, polygon: &Polygon) -> f64 {
        let area = polygon.area();
        let compactness = self.calculate_compactness(polygon);

        // Base coverage by typology
        let base_coverage = match typology {
            ParcelTypology::TypeI => 0.40,
            ParcelTypology::TypeII => 0.45,
            ParcelTypology::TypeL => 0.50,
            ParcelTypology::TypeU => 0.45,
            ParcelTypology::TypeO => 0.40,
            ParcelTypology::Irregular => 0.35,
        };

        // Adjust for parcel size
        let size_factor = if area < 1000.0 {
            1.1 // Small parcels can have higher coverage
        } else if area > 5000.0 {
            0.9 // Large parcels typically have lower coverage
        } else {
            1.0
        };

        // Adjust for compactness (more compact = higher coverage possible)
        let compactness_factor = 0.8 + compactness * 0.4; // Range: 0.8 to 1.2

        (base_coverage * size_factor * compactness_factor).min(0.65) // Cap at 65%
    }

    /// Calculate analysis confidence
    fn calculate_confidence(&self, street_edges: &[&ParcelEdge], polygon: &Polygon) -> f64 {
        let mut confidence: f64 = 1.0;

        // Reduce confidence for irregular shapes
        if !polygon.is_convex() {
            confidence *= 0.9;
        }

        // Reduce confidence if edge relationships are unclear
        if street_edges.len() >= 2 {
            let angle_diffs: Vec<f64> = street_edges
                .iter()
                .zip(street_edges.iter().skip(1))
                .map(|(e1, e2)| {
                    let diff = (e1.angle - e2.angle).abs();
                    if diff > 180.0 { 360.0 - diff } else { diff }
                })
                .collect();

            for diff in angle_diffs {
                // Penalize angles that aren't clearly 0°, 90°, or 180°
                let nearest_cardinal = [0.0, 90.0, 180.0]
                    .iter()
                    .map(|&c| (diff - c).abs())
                    .fold(f64::MAX, f64::min);

                if nearest_cardinal > self.config.angle_tolerance {
                    confidence *= 0.95;
                }
            }
        }

        // Reduce confidence for very small or very large parcels
        let area = polygon.area();
        if area < 200.0 || area > 20000.0 {
            confidence *= 0.85;
        }

        confidence.max(0.5) // Minimum 50% confidence
    }

    /// Calculate polygon compactness
    fn calculate_compactness(&self, polygon: &Polygon) -> f64 {
        let area = polygon.area();
        let perimeter = polygon.perimeter();
        if perimeter > 0.0 {
            4.0 * PI * area / (perimeter * perimeter)
        } else {
            0.0
        }
    }
}

/// Building typology compatibility matrix
pub fn get_compatibility_score(parcel: ParcelTypology, building: BuildingTypology) -> f64 {
    match (parcel, building) {
        // Type I parcels
        (ParcelTypology::TypeI, BuildingTypology::Slab) => 1.0,
        (ParcelTypology::TypeI, BuildingTypology::Point) => 0.9,
        (ParcelTypology::TypeI, BuildingTypology::L) => 0.3,
        (ParcelTypology::TypeI, BuildingTypology::U) => 0.1,
        (ParcelTypology::TypeI, BuildingTypology::O) => 0.0,

        // Type II parcels (through-block)
        (ParcelTypology::TypeII, BuildingTypology::Slab) => 1.0,
        (ParcelTypology::TypeII, BuildingTypology::Point) => 0.7,
        (ParcelTypology::TypeII, BuildingTypology::L) => 0.4,
        (ParcelTypology::TypeII, BuildingTypology::U) => 0.3,
        (ParcelTypology::TypeII, BuildingTypology::O) => 0.1,

        // Type L parcels (corner)
        (ParcelTypology::TypeL, BuildingTypology::L) => 1.0,
        (ParcelTypology::TypeL, BuildingTypology::Slab) => 0.7,
        (ParcelTypology::TypeL, BuildingTypology::Point) => 0.6,
        (ParcelTypology::TypeL, BuildingTypology::U) => 0.5,
        (ParcelTypology::TypeL, BuildingTypology::O) => 0.2,

        // Type U parcels (three sides)
        (ParcelTypology::TypeU, BuildingTypology::U) => 1.0,
        (ParcelTypology::TypeU, BuildingTypology::L) => 0.8,
        (ParcelTypology::TypeU, BuildingTypology::Slab) => 0.5,
        (ParcelTypology::TypeU, BuildingTypology::Point) => 0.4,
        (ParcelTypology::TypeU, BuildingTypology::O) => 0.7,

        // Type O parcels (full perimeter)
        (ParcelTypology::TypeO, BuildingTypology::O) => 1.0,
        (ParcelTypology::TypeO, BuildingTypology::U) => 0.8,
        (ParcelTypology::TypeO, BuildingTypology::L) => 0.6,
        (ParcelTypology::TypeO, BuildingTypology::Slab) => 0.3,
        (ParcelTypology::TypeO, BuildingTypology::Point) => 0.2,

        // Irregular parcels
        (ParcelTypology::Irregular, BuildingTypology::Point) => 0.8,
        (ParcelTypology::Irregular, BuildingTypology::Slab) => 0.7,
        (ParcelTypology::Irregular, _) => 0.5,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::rectangle;

    #[test]
    fn test_typology_detector() {
        let polygon = rectangle(100.0, 80.0);
        let detector = TypologyDetector::with_defaults();

        let edges = vec![
            ParcelEdge {
                index: 0,
                start: [0.0, 0.0],
                end: [100.0, 0.0],
                length: 100.0,
                angle: 90.0,
                edge_type: EdgeType::Street,
                street: None,
            },
            ParcelEdge {
                index: 1,
                start: [100.0, 0.0],
                end: [100.0, 80.0],
                length: 80.0,
                angle: 0.0,
                edge_type: EdgeType::Street,
                street: None,
            },
        ];

        let analysis = detector.analyze(&polygon, &edges);

        assert_eq!(analysis.parcel_typology, ParcelTypology::TypeL);
        assert!(analysis.is_corner);
        assert!(!analysis.is_through_block);
        assert!(analysis.confidence > 0.8);
    }

    #[test]
    fn test_compatibility_scores() {
        // L-shaped building should be highly compatible with corner (L) parcel
        assert!(get_compatibility_score(ParcelTypology::TypeL, BuildingTypology::L) > 0.9);

        // O-shaped building should not fit well on Type I parcel
        assert!(get_compatibility_score(ParcelTypology::TypeI, BuildingTypology::O) < 0.1);
    }
}
